//! Process-scoped state shared by classic and native CPU adapters.

use crate::callback_manager::{
    CallbackTaskArchitecture, ProcessCallbackScheduling, ProcessTimerTask, ProcessVblTask,
};
use crate::collection_manager::ProcessCollectionManagerState;
use crate::control_manager::ProcessControlManagerState;
#[cfg(test)]
use crate::control_manager::ProcessControlRecord;
use crate::display::{
    default_arrow_cursor_image, default_display_gamma, standard_mac_8bpp_clut, CursorImage,
    DisplayGamma,
};
use crate::drag_manager::DragManager;
use crate::event_queue::{EventQueue, QueuedEvent};
use crate::guest_call::{ExecutionMenuViews, SharedGuestCallStack};
use crate::guest_procedure::GuestProcedure;
use crate::list_manager::ProcessListManagerState;
use crate::memory::bus::SharedRamRegion;
use crate::memory::{GuestAddressSpace, MacMemoryBus, MemoryBus};
use crate::menu_manager::{ProcessMenuTrackingState, SharedNativeMenuSelection};
use crate::sound::{SndChannel, SndCommand, SoundManager, StereoSample};
use crate::text_edit::{ProcessTextEditManagerState, TextEditClickTracking};
use ppc::PpcMemory;
use std::cell::{Cell, RefCell, RefMut, UnsafeCell};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;
use std::hash::Hash;
use std::rc::Rc;

#[derive(Debug)]
struct ProcessMemoryRegion {
    base: u32,
    bytes: SharedRamRegion,
}

/// A process-owned file fork whose attached views share bytes immediately.
///
/// Ordinary clones are detached snapshots that share backing until a write.
/// `shared_handle` is reserved for
/// installing another index over the same process fork, such as the native
/// File Manager record and the classic VFS path map.
pub struct ProcessForkBytes(Rc<UnsafeCell<ForkBacking>>, Rc<Cell<Option<u64>>>);

/// A contiguous byte range of a shared, read-only image, such as a
/// memory-mapped disk image whose files are served without copying them.
#[derive(Clone)]
pub struct SharedImageRange {
    image: Rc<dyn AsRef<[u8]>>,
    start: usize,
    len: usize,
}

impl SharedImageRange {
    /// `None` when the range does not lie inside the image.
    pub fn new(image: Rc<dyn AsRef<[u8]>>, start: usize, len: usize) -> Option<Self> {
        let end = start.checked_add(len)?;
        ((*image).as_ref().len() >= end).then_some(Self { image, start, len })
    }

    fn bytes(&self) -> &[u8] {
        #[cfg(test)]
        IMAGE_RANGE_READS.set(IMAGE_RANGE_READS.get() + 1);
        &(*self.image).as_ref()[self.start..self.start + self.len]
    }
}

#[cfg(test)]
thread_local! {
    /// Reads of image-range bytes on this thread, so tests can show an
    /// operation leaves an image unread.
    pub(crate) static IMAGE_RANGE_READS: Cell<usize> = const { Cell::new(0) };
}

/// Owned bytes, or bytes still in a shared image. Writes and owned snapshots
/// copy an image range into owned bytes first.
#[derive(Clone)]
enum ForkBacking {
    Owned(Rc<Vec<u8>>),
    Image(SharedImageRange),
}

impl ForkBacking {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Owned(bytes) => bytes,
            Self::Image(range) => range.bytes(),
        }
    }

    fn owned(&mut self) -> &mut Rc<Vec<u8>> {
        if let Self::Image(range) = self {
            *self = Self::Owned(Rc::new(range.bytes().to_vec()));
        }
        match self {
            Self::Owned(bytes) => bytes,
            Self::Image(_) => unreachable!("image ranges were just copied"),
        }
    }
}

impl Default for ProcessForkBytes {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}

impl Clone for ProcessForkBytes {
    fn clone(&self) -> Self {
        // A new view cell keeps snapshots detached from live file indexes.
        // with_mut copies the backing bytes only if either snapshot is edited.
        // SAFETY: access is serialized by the runner, as for resource_snapshot.
        let backing = unsafe { (*self.0.get()).clone() };
        Self(Rc::new(UnsafeCell::new(backing)), Rc::new(Cell::new(self.1.get())))
    }
}

impl fmt::Debug for ProcessForkBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("ProcessForkBytes")
            .field(&&**self)
            .finish()
    }
}

impl PartialEq for ProcessForkBytes {
    fn eq(&self, other: &Self) -> bool {
        // SAFETY: as for Deref.
        let (left, right) = unsafe { (&*self.0.get(), &*other.0.get()) };
        // Views of one backing are equal without reading it, which keeps a
        // comparison of image-backed forks from touching every page.
        let same_backing = match (left, right) {
            (ForkBacking::Owned(left), ForkBacking::Owned(right)) => Rc::ptr_eq(left, right),
            (ForkBacking::Image(left), ForkBacking::Image(right)) => {
                Rc::ptr_eq(&left.image, &right.image)
                    && left.start == right.start
                    && left.len == right.len
            }
            _ => false,
        };
        same_backing || **self == **other
    }
}

impl PartialEq<Vec<u8>> for ProcessForkBytes {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<const N: usize> PartialEq<[u8; N]> for ProcessForkBytes {
    fn eq(&self, other: &[u8; N]) -> bool {
        self.as_slice() == other
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for ProcessForkBytes {
    fn eq(&self, other: &&[u8; N]) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for ProcessForkBytes {}

impl From<Vec<u8>> for ProcessForkBytes {
    fn from(bytes: Vec<u8>) -> Self {
        Self(
            Rc::new(UnsafeCell::new(ForkBacking::Owned(Rc::new(bytes)))),
            Rc::new(Cell::new(None)),
        )
    }
}

impl From<&[u8]> for ProcessForkBytes {
    fn from(bytes: &[u8]) -> Self {
        Self::from(bytes.to_vec())
    }
}

impl From<SharedImageRange> for ProcessForkBytes {
    fn from(range: SharedImageRange) -> Self {
        Self(
            Rc::new(UnsafeCell::new(ForkBacking::Image(range))),
            Rc::new(Cell::new(None)),
        )
    }
}

impl AsRef<[u8]> for ProcessForkBytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl std::ops::Deref for ProcessForkBytes {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        // SAFETY: process adapters are serialized by the runner, and normal
        // clones detach instead of creating an alias.
        unsafe { (*self.0.get()).bytes() }
    }
}

impl ProcessForkBytes {
    pub fn as_slice(&self) -> &[u8] {
        self
    }

    /// True while the bytes are still served from a shared image.
    #[cfg(test)]
    pub(crate) fn is_image_backed(&self) -> bool {
        // SAFETY: as for Deref.
        matches!(unsafe { &*self.0.get() }, ForkBacking::Image(_))
    }

    pub(crate) fn shared_handle(&self) -> Self {
        Self(Rc::clone(&self.0), Rc::clone(&self.1))
    }

    /// The bytes as an owned vector, moved out without copying when this is
    /// their only owner.
    pub(crate) fn into_vec(self) -> Vec<u8> {
        match Rc::try_unwrap(self.0).map(UnsafeCell::into_inner) {
            Ok(ForkBacking::Owned(bytes)) => {
                Rc::try_unwrap(bytes).unwrap_or_else(|bytes| bytes.to_vec())
            }
            Ok(ForkBacking::Image(range)) => range.bytes().to_vec(),
            Err(shared) => {
                // SAFETY: as for Deref.
                unsafe { (*shared.get()).bytes() }.to_vec()
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn has_cached_content_hash(&self) -> bool {
        self.1.get().is_some()
    }

    /// Hash unchanged forks once, including across attached native/classic views.
    /// Detached snapshots retain their own cache when either view is edited.
    pub(crate) fn content_hash(&self) -> u64 {
        if let Some(hash) = self.1.get() {
            return hash;
        }
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for &byte in self.as_slice() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.1.set(Some(hash));
        hash
    }

    /// Retain immutable bytes for resource records. A subsequent file write
    /// detaches the backing buffer while all attached file views stay linked.
    pub(crate) fn resource_snapshot(&self) -> crate::managers::resource::ResourceBytes {
        // SAFETY: read the backing as for Deref. A caller can still hold a
        // slice of this fork, so taking a snapshot must keep its backing alive.
        let backing = match unsafe { &*self.0.get() } {
            ForkBacking::Owned(bytes) => Rc::clone(bytes),
            ForkBacking::Image(range) => Rc::new(range.bytes().to_vec()),
        };
        crate::managers::resource::ResourceBytes::from_shared(backing)
    }

    /// Mutate this process-owned fork for one serialized operation without
    /// allowing the mutable byte reference to escape.
    pub fn with_mut<R>(&mut self, operation: impl FnOnce(&mut Vec<u8>) -> R) -> R {
        // Invalidate before exposing bytes, including when the operation unwinds.
        self.1.set(None);
        // SAFETY: the process runner serializes attached adapter access. The
        // closure keeps the mutable reference scoped to this operation.
        unsafe { operation(Rc::make_mut((*self.0.get()).owned())) }
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Path index for process-owned fork bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessForkMap(HashMap<String, ProcessForkBytes>);

impl std::ops::Deref for ProcessForkMap {
    type Target = HashMap<String, ProcessForkBytes>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ProcessForkMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl ProcessForkMap {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn insert(
        &mut self,
        path: String,
        bytes: impl Into<ProcessForkBytes>,
    ) -> Option<ProcessForkBytes> {
        self.0.insert(path, bytes.into())
    }

    pub fn get<Q>(&self, path: &Q) -> Option<&[u8]>
    where
        String: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.0.get(path).map(|bytes| &**bytes)
    }

    pub fn with_entry_mut<Q, R>(
        &mut self,
        path: &Q,
        operation: impl FnOnce(&mut Vec<u8>) -> R,
    ) -> Option<R>
    where
        String: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.0
            .get_mut(path)
            .map(|bytes| bytes.with_mut(operation))
    }

    pub(crate) fn get_shared<Q>(&self, path: &Q) -> Option<&ProcessForkBytes>
    where
        String: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.0.get(path)
    }

    pub(crate) fn insert_shared(
        &mut self,
        path: String,
        bytes: &ProcessForkBytes,
    ) -> Option<ProcessForkBytes> {
        self.0.insert(path, bytes.shared_handle())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessVfsFileRecord {
    pub path: String,
    pub data: ProcessForkBytes,
    pub creator: u32,
    pub file_type: u32,
    pub finder_flags: u16,
    pub dirty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessVfsDirectory {
    pub dir_id: u32,
    pub parent_dir_id: u32,
    pub path: String,
    pub creator: u32,
    pub file_type: u32,
    pub finder_flags: u16,
    pub dirty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessVfsVolumeRecord {
    pub ref_num: i16,
    pub name: String,
    pub root_dir_id: u32,
    pub attributes: u16,
    pub file_count: u16,
    pub allocation_block_count: u16,
    pub allocation_block_size: u32,
    pub clump_size: u32,
    pub free_blocks: u16,
    pub bitmap_start: u16,
    pub allocation_pointer: u16,
    pub allocation_start: u16,
    pub next_catalog_id: u32,
    pub created_date: u32,
    pub modified_date: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ProcessVfsMetadata {
    pub finder_location_and_folder: [u8; 6],
    pub backup_date: u32,
    pub extended_finder_info: [u8; 16],
    pub file_id: u32,
    pub parent_dir_id: u32,
    pub file_type: u32,
    pub creator: u32,
    pub finder_flags: u16,
    pub created_date: u32,
    pub modified_date: u32,
}

fn process_native_vfs_catalogue_is_pristine(
    volumes: &[ProcessVfsVolumeRecord],
    directories: &[ProcessVfsDirectory],
) -> bool {
    if !volumes.is_empty() {
        return false;
    }
    let expected = [
        ("", 2, 1),
        ("System Folder", 16, 2),
        ("System Folder/Preferences", 17, 16),
        ("System Folder/Extensions", 18, 16),
    ];
    directories.len() <= expected.len()
        && directories.iter().all(|directory| {
            !directory.dirty
                && expected.iter().any(|(path, dir_id, parent_dir_id)| {
                    directory.path == *path
                        && directory.dir_id == *dir_id
                        && directory.parent_dir_id == *parent_dir_id
                })
        })
}

fn process_vfs_directories_are_pristine(directories: &[ProcessVfsDirectory]) -> bool {
    if directories.is_empty() {
        return true;
    }
    let expected = [
        ("", 2, 1),
        ("System Folder", 16, 2),
        ("System Folder/Preferences", 17, 16),
        ("System Folder/Extensions", 18, 16),
    ];
    directories.len() <= expected.len()
        && directories.iter().all(|directory| {
            !directory.dirty
                && expected.iter().any(|(path, dir_id, parent_dir_id)| {
                    directory.path == *path
                        && directory.dir_id == *dir_id
                        && directory.parent_dir_id == *parent_dir_id
                })
        })
}

/// Native record index backed by the canonical process data-fork map.
#[derive(Debug, Default)]
pub(crate) struct ProcessVfsFileRecords {
    records: Vec<ProcessVfsFileRecord>,
    data_forks: SharedProcessValue<ProcessForkMap>,
    version: u64,
}

impl Clone for ProcessVfsFileRecords {
    fn clone(&self) -> Self {
        Self::from(self.records.clone())
    }
}

impl From<Vec<ProcessVfsFileRecord>> for ProcessVfsFileRecords {
    fn from(records: Vec<ProcessVfsFileRecord>) -> Self {
        let mut result = Self::default();
        for record in records {
            result.push(record);
        }
        result
    }
}

impl std::ops::Deref for ProcessVfsFileRecords {
    type Target = Vec<ProcessVfsFileRecord>;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl std::ops::DerefMut for ProcessVfsFileRecords {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.version = self.version.wrapping_add(1);
        &mut self.records
    }
}

impl ProcessVfsFileRecords {
    pub(crate) fn version(&self) -> u64 {
        self.version
    }

    pub(crate) fn push(&mut self, record: ProcessVfsFileRecord) {
        self.version = self.version.wrapping_add(1);
        if !record.path.is_empty() {
            self.data_forks
                .insert_shared(record.path.clone(), &record.data);
        }
        self.records.push(record);
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&ProcessVfsFileRecord) -> bool) {
        self.version = self.version.wrapping_add(1);
        let mut removed_paths = Vec::new();
        self.records.retain(|record| {
            if keep(record) {
                true
            } else {
                removed_paths.push(record.path.clone());
                false
            }
        });
        for path in removed_paths {
            if !self.records.iter().any(|record| record.path.eq_ignore_ascii_case(&path)) {
                self.data_forks.remove(&path);
            }
        }
    }

    pub(crate) fn replace(&mut self, records: Vec<ProcessVfsFileRecord>) {
        self.version = self.version.wrapping_add(1);
        self.records.clear();
        self.data_forks.clear();
        for record in records {
            self.push(record);
        }
    }

    pub(crate) fn rename_path(&mut self, old_path: &str, new_path: &str) -> bool {
        let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.path.eq_ignore_ascii_case(old_path))
        else {
            return false;
        };
        self.version = self.version.wrapping_add(1);
        let fork_key = self
            .data_forks
            .keys()
            .find(|path| path.eq_ignore_ascii_case(old_path))
            .cloned();
        if let Some(fork_key) = fork_key {
            if let Some(bytes) = self.data_forks.remove(&fork_key) {
                self.data_forks.insert(new_path.to_string(), bytes);
            }
        }
        record.path = new_path.to_string();
        record.dirty = true;
        true
    }

    fn merge_from(&mut self, source: &mut Self) {
        self.version = self.version.wrapping_add(1);
        for record in source.records.drain(..) {
            if self
                .records
                .iter()
                .any(|existing| existing.path.eq_ignore_ascii_case(&record.path))
            {
                continue;
            }
            self.push(record);
        }
        let forks = source.data_forks.take();
        for (path, bytes) in forks.0 {
            if self
                .data_forks
                .keys()
                .any(|existing| existing.eq_ignore_ascii_case(&path))
            {
                continue;
            }
            self.data_forks.insert_shared(path, &bytes);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOpenFileRecord {
    pub ref_num: i16,
    pub path: String,
    pub position: u32,
}

/// Detached-by-default open-file records for one process File Manager.
///
/// Native code uses the record slice directly. The classic adapter installs
/// map-shaped path and position views over the same allocation so both ABIs
/// observe one refnum and one file mark during Mixed Mode calls.
#[derive(Debug)]
pub(crate) struct SharedProcessOpenFiles(Rc<UnsafeCell<Vec<ProcessOpenFileRecord>>>);

impl Default for SharedProcessOpenFiles {
    fn default() -> Self {
        Self(Rc::new(UnsafeCell::new(Vec::new())))
    }
}

impl Clone for SharedProcessOpenFiles {
    fn clone(&self) -> Self {
        Self::from_records((**self).clone())
    }
}

impl std::ops::Deref for SharedProcessOpenFiles {
    type Target = Vec<ProcessOpenFileRecord>;

    fn deref(&self) -> &Self::Target {
        // SAFETY: process adapters execute serially and ordinary clones detach.
        unsafe { &*self.0.get() }
    }
}

impl SharedProcessOpenFiles {
    fn from_records(records: Vec<ProcessOpenFileRecord>) -> Self {
        Self(Rc::new(UnsafeCell::new(records)))
    }

    pub(crate) fn shared_handle(&self) -> Self {
        Self(Rc::clone(&self.0))
    }

    pub(crate) fn positions(&self) -> SharedProcessOpenFilePositions {
        SharedProcessOpenFilePositions(Rc::clone(&self.0))
    }

    pub(crate) fn with_mut<R>(
        &mut self,
        operation: impl FnOnce(&mut Vec<ProcessOpenFileRecord>) -> R,
    ) -> R {
        // SAFETY: process adapters execute serially, and the closure keeps the
        // mutable record view scoped to one operation.
        unsafe { operation(&mut *self.0.get()) }
    }

    #[cfg(test)]
    pub(crate) fn push(&mut self, record: ProcessOpenFileRecord) {
        self.with_mut(|records| records.push(record));
    }

    #[cfg(test)]
    pub(crate) fn with_record_mut<R>(
        &mut self,
        index: usize,
        operation: impl FnOnce(&mut ProcessOpenFileRecord) -> R,
    ) -> Option<R> {
        self.with_mut(|records| records.get_mut(index).map(operation))
    }

    pub(crate) fn get(&self, ref_num: &u16) -> Option<&String> {
        let ref_num = i16::try_from(*ref_num).ok()?;
        self.iter()
            .find(|record| record.ref_num == ref_num)
            .map(|record| &record.path)
    }

    pub(crate) fn insert(&mut self, ref_num: u16, path: String) -> Option<String> {
        let Ok(ref_num) = i16::try_from(ref_num) else {
            return None;
        };
        self.with_mut(|records| {
            if let Some(record) = records.iter_mut().find(|record| record.ref_num == ref_num) {
                return Some(std::mem::replace(&mut record.path, path));
            }
            records.push(ProcessOpenFileRecord {
                ref_num,
                path,
                position: 0,
            });
            None
        })
    }

    pub(crate) fn remove(&mut self, ref_num: &u16) -> Option<String> {
        let ref_num = i16::try_from(*ref_num).ok()?;
        self.with_mut(|records| {
            let index = records
                .iter()
                .position(|record| record.ref_num == ref_num)?;
            Some(records.remove(index).path)
        })
    }

    pub(crate) fn contains_key(&self, ref_num: &u16) -> bool {
        self.get(ref_num).is_some()
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Classic File Manager position-map view over process open-file records.
#[derive(Debug)]
pub(crate) struct SharedProcessOpenFilePositions(
    Rc<UnsafeCell<Vec<ProcessOpenFileRecord>>>,
);

impl SharedProcessOpenFilePositions {
    fn with_records_mut<R>(
        &mut self,
        operation: impl FnOnce(&mut Vec<ProcessOpenFileRecord>) -> R,
    ) -> R {
        // SAFETY: this view shares the same serialized process allocation as
        // `SharedProcessOpenFiles`; the record borrow cannot escape.
        unsafe { operation(&mut *self.0.get()) }
    }

    pub(crate) fn get(&self, ref_num: &u16) -> Option<&u32> {
        let ref_num = i16::try_from(*ref_num).ok()?;
        // SAFETY: this view shares the same serialized process allocation as
        // `SharedProcessOpenFiles`.
        unsafe { &*self.0.get() }
            .iter()
            .find(|record| record.ref_num == ref_num)
            .map(|record| &record.position)
    }

    pub(crate) fn with_position_mut<R>(
        &mut self,
        ref_num: &u16,
        operation: impl FnOnce(&mut u32) -> R,
    ) -> Option<R> {
        let ref_num = i16::try_from(*ref_num).ok()?;
        self.with_records_mut(|records| {
            records
                .iter_mut()
                .find(|record| record.ref_num == ref_num)
                .map(|record| operation(&mut record.position))
        })
    }

    pub(crate) fn insert(&mut self, ref_num: u16, position: usize) -> Option<usize> {
        let position = u32::try_from(position).unwrap_or(u32::MAX);
        if let Some(old) = self.get(&ref_num).copied() {
            self.with_position_mut(&ref_num, |current| *current = position)
                .expect("open file disappeared while updating its position");
            return usize::try_from(old).ok();
        }
        let Ok(ref_num) = i16::try_from(ref_num) else {
            return None;
        };
        self.with_records_mut(|records| {
            // Some focused File Manager fixtures seed the mark before the
            // path. A later path insertion fills this same canonical record.
            records.push(ProcessOpenFileRecord {
                ref_num,
                path: String::new(),
                position,
            });
        });
        None
    }

    pub(crate) fn remove(&mut self, ref_num: &u16) -> Option<usize> {
        self.get(ref_num)
            .copied()
            .and_then(|position| usize::try_from(position).ok())
    }

    #[cfg(test)]
    pub(crate) fn contains_key(&self, ref_num: &u16) -> bool {
        self.get(ref_num).is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessStdioStreamRecord {
    /// A byte to return before reading at the physical file position.
    pub(crate) pushback: Option<u8>,
    pub(crate) ref_num: Option<i16>,
    pub(crate) path: Option<String>,
    pub(crate) position: u32,
    pub(crate) standard: bool,
    pub(crate) readable: bool,
    pub(crate) writable: bool,
    pub(crate) append: bool,
    pub(crate) closed: bool,
    pub(crate) eof: bool,
    pub(crate) error: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessResourceFileRecord {
    pub ref_num: i16,
    pub path: String,
    /// Native resource access mode; None preserves legacy untracked opens.
    pub writable: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessVfsResourceFileRecord {
    pub path: String,
    pub creator: u32,
    pub file_type: u32,
    pub finder_flags: u16,
    pub resource_len: u32,
    pub raw_data: Option<ProcessForkBytes>,
    pub map_attrs: u16,
    pub dirty: bool,
}

/// Native resource-file index backed by the canonical process fork map.
#[derive(Debug, Default)]
pub(crate) struct ProcessVfsResourceFileRecords {
    records: Vec<ProcessVfsResourceFileRecord>,
    resource_forks: SharedProcessValue<ProcessForkMap>,
    version: u64,
}

impl Clone for ProcessVfsResourceFileRecords {
    fn clone(&self) -> Self {
        let mut result = Self::from(self.records.clone());
        for (path, bytes) in self.resource_forks.iter() {
            result.update_fork(path, bytes);
        }
        result
    }
}

impl From<Vec<ProcessVfsResourceFileRecord>> for ProcessVfsResourceFileRecords {
    fn from(records: Vec<ProcessVfsResourceFileRecord>) -> Self {
        let mut result = Self::default();
        for record in records {
            result.push(record);
        }
        result
    }
}

impl std::ops::Deref for ProcessVfsResourceFileRecords {
    type Target = Vec<ProcessVfsResourceFileRecord>;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl std::ops::DerefMut for ProcessVfsResourceFileRecords {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.version = self.version.wrapping_add(1);
        &mut self.records
    }
}

impl ProcessVfsResourceFileRecords {
    pub(crate) fn version(&self) -> u64 {
        self.version
    }

    pub(crate) fn push(&mut self, record: ProcessVfsResourceFileRecord) {
        self.version = self.version.wrapping_add(1);
        if !record.path.is_empty() {
            if let Some(raw_data) = &record.raw_data {
                self.resource_forks
                    .insert_shared(record.path.clone(), raw_data);
            } else if !self.resource_forks.contains_key(&record.path) {
                self.resource_forks.insert(record.path.clone(), Vec::new());
            }
        }
        self.records.push(record);
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&ProcessVfsResourceFileRecord) -> bool) {
        self.version = self.version.wrapping_add(1);
        let mut removed_paths = Vec::new();
        self.records.retain(|record| {
            if keep(record) {
                true
            } else {
                removed_paths.push(record.path.clone());
                false
            }
        });
        for path in removed_paths {
            if !self.records.iter().any(|record| record.path.eq_ignore_ascii_case(&path)) {
                self.resource_forks.remove(&path);
            }
        }
    }

    pub(crate) fn replace(&mut self, records: Vec<ProcessVfsResourceFileRecord>) {
        self.version = self.version.wrapping_add(1);
        self.records.clear();
        self.resource_forks.clear();
        for record in records {
            self.push(record);
        }
    }

    pub(crate) fn rename_path(&mut self, old_path: &str, new_path: &str) -> bool {
        let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.path.eq_ignore_ascii_case(old_path))
        else {
            return false;
        };
        self.version = self.version.wrapping_add(1);
        let fork_key = self
            .resource_forks
            .keys()
            .find(|path| path.eq_ignore_ascii_case(old_path))
            .cloned();
        if let Some(fork_key) = fork_key {
            if let Some(bytes) = self.resource_forks.remove(&fork_key) {
                self.resource_forks.insert(new_path.to_string(), bytes);
            }
        }
        record.path = new_path.to_string();
        record.dirty = true;
        true
    }

    pub(crate) fn update_fork(&mut self, path: &str, bytes: &[u8]) {
        self.version = self.version.wrapping_add(1);
        let key = self
            .resource_forks
            .keys()
            .find(|candidate| candidate.eq_ignore_ascii_case(path))
            .cloned()
            .unwrap_or_else(|| path.to_string());
        if self
            .resource_forks
            .get(&key)
            .is_some_and(|current| current[..] == bytes[..])
        {
            return;
        }
        if self
            .resource_forks
            .with_entry_mut(&key, |target| {
                target.clear();
                target.extend_from_slice(bytes);
            })
            .is_none()
        {
            self.resource_forks.insert(key, bytes.to_vec());
        }
    }

    pub(crate) fn fork(&self, path: &str) -> Option<&[u8]> {
        self.resource_forks.get(path)
    }

    fn merge_from(&mut self, source: &mut Self) {
        self.version = self.version.wrapping_add(1);
        for record in source.records.drain(..) {
            if self
                .records
                .iter()
                .any(|existing| existing.path.eq_ignore_ascii_case(&record.path))
            {
                continue;
            }
            self.push(record);
        }
        let forks = source.resource_forks.take();
        for (path, bytes) in forks.0 {
            if self
                .resource_forks
                .keys()
                .any(|existing| existing.eq_ignore_ascii_case(&path))
            {
                continue;
            }
            self.resource_forks.insert_shared(path, &bytes);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessVfsResourceRecord {
    pub ref_num: i16,
    pub path: String,
    pub res_type: u32,
    pub res_id: i16,
    pub name: Vec<u8>,
    pub data: crate::managers::resource::ResourceBytes,
    pub raw_data: Option<crate::managers::resource::ResourceBytes>,
    pub raw_attrs: Option<u16>,
    pub attrs: u16,
    pub handle: u32,
}

/// Native VFS resource records with a lazy `(res_type, res_id)` index.
///
/// Any mutable borrow via `DerefMut` invalidates the index so callers that
/// mutate `ref_num`, `res_type`, `res_id`, `path`, or vector ordering cannot
/// leave stale entries behind. Targeted helpers (`push`, `extend`,
/// `set_handle`, `clear_handle`) preserve or incrementally maintain the index.
#[derive(Debug, Default)]
pub(crate) struct ProcessVfsResourceRecords {
    records: Vec<ProcessVfsResourceRecord>,
    by_type_id: std::cell::RefCell<Option<HashMap<(u32, i16), Vec<usize>>>>,
}

impl Clone for ProcessVfsResourceRecords {
    fn clone(&self) -> Self {
        Self {
            records: self.records.clone(),
            by_type_id: std::cell::RefCell::new(None),
        }
    }
}

impl PartialEq for ProcessVfsResourceRecords {
    fn eq(&self, other: &Self) -> bool {
        self.records == other.records
    }
}

impl PartialEq<Vec<ProcessVfsResourceRecord>> for ProcessVfsResourceRecords {
    fn eq(&self, other: &Vec<ProcessVfsResourceRecord>) -> bool {
        self.records == *other
    }
}

impl Eq for ProcessVfsResourceRecords {}

impl<'a> IntoIterator for &'a ProcessVfsResourceRecords {
    type Item = &'a ProcessVfsResourceRecord;
    type IntoIter = std::slice::Iter<'a, ProcessVfsResourceRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

impl From<Vec<ProcessVfsResourceRecord>> for ProcessVfsResourceRecords {
    fn from(records: Vec<ProcessVfsResourceRecord>) -> Self {
        Self {
            records,
            by_type_id: std::cell::RefCell::new(None),
        }
    }
}

impl std::ops::Deref for ProcessVfsResourceRecords {
    type Target = Vec<ProcessVfsResourceRecord>;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl std::ops::DerefMut for ProcessVfsResourceRecords {
    fn deref_mut(&mut self) -> &mut Self::Target {
        *self.by_type_id.get_mut() = None;
        &mut self.records
    }
}

impl ProcessVfsResourceRecords {
    pub(crate) fn push(&mut self, record: ProcessVfsResourceRecord) {
        let index = self.records.len();
        let key = (record.res_type, record.res_id);
        self.records.push(record);
        if let Some(map) = self.by_type_id.get_mut().as_mut() {
            map.entry(key).or_default().push(index);
        }
    }

    #[cfg(test)]
    pub(crate) fn extend(&mut self, records: impl IntoIterator<Item = ProcessVfsResourceRecord>) {
        for record in records {
            self.push(record);
        }
    }

    #[cfg(test)]
    pub(crate) fn has_type_id_index(&self) -> bool {
        self.by_type_id.borrow().is_some()
    }

    pub(crate) fn replace(&mut self, records: Vec<ProcessVfsResourceRecord>) {
        *self.by_type_id.get_mut() = None;
        self.records = records;
    }

    pub(crate) fn set_handle(&mut self, index: usize, handle: u32) {
        self.records[index].handle = handle;
    }

    pub(crate) fn clear_handle(&mut self, handle: u32) {
        for record in &mut self.records {
            if record.handle == handle {
                record.handle = 0;
            }
        }
    }

    pub(crate) fn with_type_id_candidates<R>(
        &self,
        res_type: u32,
        res_id: i16,
        f: impl FnOnce(&[ProcessVfsResourceRecord], &[usize]) -> R,
    ) -> R {
        let mut cache = self.by_type_id.borrow_mut();
        let map = cache.get_or_insert_with(|| {
            let mut map: HashMap<(u32, i16), Vec<usize>> = HashMap::new();
            for (index, record) in self.records.iter().enumerate() {
                map.entry((record.res_type, record.res_id))
                    .or_default()
                    .push(index);
            }
            map
        });
        let indices = map.get(&(res_type, res_id)).map(Vec::as_slice).unwrap_or(&[]);
        f(&self.records, indices)
    }
}

/// Guest-memory view of one open classic resource file.
#[derive(Clone, Debug, Default)]
pub(crate) struct ProcessResourceFileMap {
    pub(crate) loaded: HashMap<([u8; 4], i16), u32>,
    pub(crate) named: HashMap<([u8; 4], String), (i16, u32)>,
    pub(crate) names_by_id: HashMap<([u8; 4], i16), String>,
    pub(crate) attrs: HashMap<([u8; 4], i16), u8>,
    pub(crate) map_attrs: u16,
}

/// Open classic resource-file chain for one process.
#[derive(Clone, Debug, Default)]
pub(crate) struct ProcessLoadedResources {
    pub(crate) files: HashMap<u16, ProcessResourceFileMap>,
    pub(crate) names: HashMap<u16, String>,
    pub(crate) search_order: Vec<u16>,
    pub(crate) current_file: u16,
}

/// Process-owned Resource Manager bookkeeping used by CPU adapters.
#[derive(Clone, Debug, Default)]
pub struct ProcessResourceManagerState {
    /// Current resource file for the process, shared by every CPU adapter.
    /// `ProcessLoadedResources::current_file` remains the classic file-chain
    /// cursor, while this is the architecture-neutral `CurResFile` value.
    pub(crate) current_resource_file: SharedProcessValue<i16>,
    /// True after `UseResFile(0)` selected the System file. The HLE chain
    /// has no System resource map, so internal key 0 is shared with the
    /// application map; this keeps the two selections apart.
    /// Inside Macintosh Volume I (1985), p. I-116.
    pub(crate) system_map_selected: bool,
    /// How many times PowerPC code has selected the current resource file
    /// (UseResFile, LMSetCurMap, the OpenResFile family, CloseResFile). A
    /// paused 68K call can tell a new PowerPC selection from none, even when
    /// it names the same internal refnum as before.
    pub(crate) powerpc_selections: u64,
    /// Resource loading and purge policy shared by every CPU gateway.
    pub(crate) policy: SharedProcessResourcePolicy,
    pub(crate) loaded_handles: HashMap<u32, (u32, [u8; 4], i16)>,
    pub(crate) resource_handles_by_key: HashMap<(u16, [u8; 4], i16), u32>,
    pub(crate) detached_handles: HashMap<u32, ([u8; 4], i16)>,
    pub(crate) resource_handle_files: HashMap<u32, u16>,
    pub(crate) detached_handle_files: HashMap<u32, u16>,
    pub(crate) resources: Option<ProcessLoadedResources>,
    pub(crate) resource_file_order: HashMap<u16, Vec<([u8; 4], i16)>>,
    pub(crate) resource_backing_data: HashMap<(u16, [u8; 4], i16), Vec<u8>>,
    pub(crate) resident_resources: HashSet<(u16, [u8; 4], i16)>,
    pub(crate) resource_files: Vec<ProcessResourceFileRecord>,
    pub(crate) vfs_resource_files: ProcessVfsResourceFileRecords,
    pub(crate) vfs_resources: ProcessVfsResourceRecords,
    /// Open resource files whose map in guest memory may no longer match
    /// the file, brought back in line when the current trap returns.
    pub(crate) stale_guest_resource_maps: HashSet<u16>,
    /// Open resource files written out since their guest map last took its
    /// header and data offsets from the fork.
    pub(crate) rewritten_guest_resource_maps: HashSet<u16>,
}

/// Process-wide Resource Manager switches that are not represented in a
/// resource map. Inside Macintosh Volume I (1985), pp. I-118 and I-126.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessResourcePolicyState {
    res_load: bool,
    res_purge: bool,
}

/// Process-wide display transfer state shared by QuickDraw and the video
/// driver gateways. The table and explicit-install bit are one value so an
/// attached CPU adapter cannot observe a partially published update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessDisplayGammaState {
    table: DisplayGamma,
    explicit: bool,
}

impl Default for ProcessDisplayGammaState {
    fn default() -> Self {
        Self {
            table: default_display_gamma(),
            explicit: false,
        }
    }
}

impl ProcessDisplayGammaState {
    pub(crate) fn is_pristine(&self) -> bool {
        !self.explicit
            && (self
                .table
                .iter()
                .all(|channel| channel.iter().all(|component| *component == 0))
                || self.table == default_display_gamma())
    }
}

impl Default for ProcessResourcePolicyState {
    fn default() -> Self {
        Self {
            res_load: true,
            res_purge: false,
        }
    }
}

impl ProcessResourcePolicyState {
    pub(crate) fn res_load(&self) -> bool {
        self.res_load
    }

    pub(crate) fn set_res_load(&mut self, enabled: bool) {
        self.res_load = enabled;
    }

    pub(crate) fn res_purge(&self) -> bool {
        self.res_purge
    }

    pub(crate) fn set_res_purge(&mut self, enabled: bool) {
        self.res_purge = enabled;
    }

    pub(crate) fn is_pristine(&self) -> bool {
        *self == Self::default()
    }
}

fn process_resource_manager_runtime_is_empty(manager: &ProcessResourceManagerState) -> bool {
    manager.loaded_handles.is_empty()
        && manager.resource_handles_by_key.is_empty()
        && manager.detached_handles.is_empty()
        && manager.resource_handle_files.is_empty()
        && manager.detached_handle_files.is_empty()
        && manager.resources.is_none()
        && manager.resource_file_order.is_empty()
        && manager.resource_backing_data.is_empty()
        && manager.resident_resources.is_empty()
        && manager.resource_files.is_empty()
}

impl ProcessResourceManagerState {
    pub(crate) fn is_pristine(&self) -> bool {
        process_resource_manager_runtime_is_empty(self)
            && *self.current_resource_file == 0
            && self.policy.is_pristine()
            && self.vfs_resource_files.is_empty()
            && self.vfs_resources.is_empty()
    }

    fn publish_classic_current_file(&mut self) {
        if *self.current_resource_file != 0 {
            return;
        }
        let classic_selection = self
            .resources
            .as_ref()
            .map_or(0, |resources| resources.current_file as i16);
        if classic_selection != 0 {
            self.current_resource_file
                .with_mut(|current_file| *current_file = classic_selection);
        }
    }

    fn merge_from(&mut self, source: &mut Self) {
        let source_runtime_is_empty = process_resource_manager_runtime_is_empty(source);
        let target_runtime_is_empty = process_resource_manager_runtime_is_empty(self);
        assert!(
            source_runtime_is_empty || target_runtime_is_empty,
            "cannot attach two active process Resource Managers"
        );
        self.publish_classic_current_file();
        source.publish_classic_current_file();
        source
            .current_resource_file
            .attach_copy_to(&self.current_resource_file, |refnum| *refnum == 0);
        self.powerpc_selections = self.powerpc_selections.max(source.powerpc_selections);
        source.policy.attach_to(&self.policy);

        self.vfs_resource_files
            .merge_from(&mut source.vfs_resource_files);
        for resource in source.vfs_resources.drain(..) {
            if self.vfs_resources.iter().any(|existing| {
                existing.path.eq_ignore_ascii_case(&resource.path)
                    && existing.res_type == resource.res_type
                    && existing.res_id == resource.res_id
            }) {
                continue;
            }
            self.vfs_resources.push(resource);
        }

        if target_runtime_is_empty && !source_runtime_is_empty {
            self.loaded_handles = std::mem::take(&mut source.loaded_handles);
            self.resource_handles_by_key = std::mem::take(&mut source.resource_handles_by_key);
            self.detached_handles = std::mem::take(&mut source.detached_handles);
            self.resource_handle_files = std::mem::take(&mut source.resource_handle_files);
            self.detached_handle_files = std::mem::take(&mut source.detached_handle_files);
            self.resources = std::mem::take(&mut source.resources);
            self.resource_file_order = std::mem::take(&mut source.resource_file_order);
            self.resource_backing_data = std::mem::take(&mut source.resource_backing_data);
            self.resident_resources = std::mem::take(&mut source.resident_resources);
            self.resource_files = std::mem::take(&mut source.resource_files);
        }
    }
}

/// Canonical File Manager and Resource Manager storage for one process.
///
/// These managers belong to the process, not to the currently executing
/// instruction set. Keeping their records behind one ownership handle lets
/// native and classic adapters converge on the same mutations during nested
/// Mixed Mode calls. Inside Macintosh: Files (1992), pp. 1-7--1-9; Inside
/// Macintosh Volume I (1985), pp. I-109--I-110.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PendingFileCompletion {
    pub(crate) parameter_block: u32,
    pub(crate) completion_addr: u32,
    pub(crate) result: i16,
}

/// fsRtParID: the parent directory ID of every volume's root directory.
pub(crate) const HFS_ROOT_PARENT_DIR_ID: u32 = 1;
/// fsRtDirID: the directory ID of every volume's root directory.
pub(crate) const HFS_ROOT_DIR_ID: u32 = 2;

// Directory IDs are scoped by volume: each volume's root directory is
// fsRtDirID (2), its parent is fsRtParID (1), and it bears the volume's name.
// Inside Macintosh: Files (1992), pp. 1-27 and 2-85.
//
// The process VFS stores every mounted (non-boot) volume as a top-level
// folder of the shared root, so internally its root has a unique ID whose
// parent is the boot root. These helpers convert between that internal ID
// and the per-volume IDs that File Manager callers see.

/// A mount point is a storage detail. Its root belongs to the volume list,
/// so it must contribute neither a catalog index nor a child count.
pub(crate) fn process_catalog_child_directory(
    volumes: &[ProcessVfsVolumeRecord],
    parent: u32,
    child: &ProcessVfsDirectory,
) -> bool {
    child.parent_dir_id == parent
        && child.dir_id != parent
        && (parent != HFS_ROOT_DIR_ID
            || !volumes.iter().any(|volume| volume.root_dir_id == child.dir_id))
}

/// The internal root directory ID of a mounted (non-boot) volume.
pub(crate) fn process_mounted_volume_root_dir_id(
    volumes: &[ProcessVfsVolumeRecord],
    volume_ref_num: i16,
) -> Option<u32> {
    volumes
        .iter()
        .find(|volume| volume.ref_num == volume_ref_num)
        .map(|volume| volume.root_dir_id)
        .filter(|&root_dir_id| root_dir_id != HFS_ROOT_DIR_ID)
}

/// The internal directory ID named by a caller's directory ID on a volume:
/// fsRtDirID on a mounted volume selects that volume's root.
pub(crate) fn process_volume_dir_id(
    volumes: &[ProcessVfsVolumeRecord],
    volume_ref_num: i16,
    dir_id: u32,
) -> u32 {
    if dir_id == HFS_ROOT_DIR_ID {
        if let Some(root_dir_id) = process_mounted_volume_root_dir_id(volumes, volume_ref_num) {
            return root_dir_id;
        }
    }
    dir_id
}

/// The caller-visible ID, on the given volume, of an internal directory ID:
/// the volume's root is fsRtDirID. IDs reported with any other volume
/// reference are unchanged.
pub(crate) fn process_hfs_dir_id(
    volumes: &[ProcessVfsVolumeRecord],
    volume_ref_num: i16,
    dir_id: u32,
) -> u32 {
    if process_mounted_volume_root_dir_id(volumes, volume_ref_num) == Some(dir_id) {
        HFS_ROOT_DIR_ID
    } else {
        dir_id
    }
}

/// The caller-visible parent ID, on the given volume, of a directory:
/// fsRtParID for the volume's root, and fsRtDirID for an item at that root.
pub(crate) fn process_hfs_directory_parent_id(
    volumes: &[ProcessVfsVolumeRecord],
    volume_ref_num: i16,
    dir_id: u32,
    parent_dir_id: u32,
) -> u32 {
    if process_mounted_volume_root_dir_id(volumes, volume_ref_num) == Some(dir_id) {
        HFS_ROOT_PARENT_DIR_ID
    } else {
        process_hfs_dir_id(volumes, volume_ref_num, parent_dir_id)
    }
}

/// The volume that holds a process VFS path, or `None` for the boot volume.
pub(crate) fn process_volume_for_vfs_path<'a>(
    volumes: &'a [ProcessVfsVolumeRecord],
    directories: &[ProcessVfsDirectory],
    path: &str,
) -> Option<&'a ProcessVfsVolumeRecord> {
    volumes.iter().find(|volume| {
        directories
            .iter()
            .find(|directory| directory.dir_id == volume.root_dir_id)
            .is_some_and(|root| {
                !root.path.is_empty()
                    && (path.eq_ignore_ascii_case(&root.path)
                        || path.get(..root.path.len() + 1).is_some_and(|prefix| {
                            prefix.ends_with('/')
                                && prefix[..root.path.len()].eq_ignore_ascii_case(&root.path)
                        }))
            })
    })
}

/// One open File Manager working directory for the process.
///
/// Working-directory reference numbers are process-wide access paths, not
/// CPU-adapter state. Inside Macintosh: Files (1992), pp. 2-173--2-183.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessWorkingDirectory {
    pub(crate) ref_num: i16,
    pub(crate) volume_ref_num: i16,
    pub(crate) dir_id: u32,
    pub(crate) proc_id: u32,
}

#[derive(Debug, Clone)]
pub struct ProcessFileSystemState {
    pub(crate) files: SharedProcessOpenFiles,
    /// Access paths granted write permission, shared by both CPU adapters.
    /// Inside Macintosh: Files (1992), pp. 2-7--2-8.
    pub(crate) writable_refnums: SharedProcessValue<HashSet<u16>>,
    /// Completed asynchronous requests awaiting `ioResult` publication and
    /// optional completion-procedure delivery. Inside Macintosh: Files
    /// (1992), p. 2-238.
    pub(crate) pending_completions: SharedProcessValue<VecDeque<PendingFileCompletion>>,
    pub(crate) working_directories:
        SharedProcessValue<HashMap<i16, ProcessWorkingDirectory>>,
    pub(crate) next_working_directory_ref_num: SharedProcessValue<i16>,
    pub(crate) application_working_directory_ref_num: SharedProcessValue<i16>,
    pub(crate) stdio_streams: HashMap<u32, ProcessStdioStreamRecord>,
    pub(crate) vfs_volumes: SharedProcessValue<Vec<ProcessVfsVolumeRecord>>,
    pub(crate) next_vfs_volume_ref_num: SharedProcessValue<i16>,
    pub(crate) vfs_directories: SharedProcessValue<ProcessVfsDirectoryRecords>,
    pub(crate) next_vfs_dir_id: SharedProcessValue<u32>,
    pub(crate) default_dir_id: SharedProcessValue<u32>,
    pub(crate) classic_vfs_metadata: SharedProcessValue<ProcessVfsMetadataMap>,
    pub(crate) classic_locked_files: SharedProcessValue<HashSet<String>>,
    pub(crate) classic_next_vfs_file_id: SharedProcessValue<u32>,
    pub(crate) classic_next_vfs_timestamp: SharedProcessValue<u32>,
    pub(crate) vfs_files: ProcessVfsFileRecords,
    pub(crate) deleted_vfs_file_paths: Vec<String>,
    /// Normalized VFS path of the launched application, shared by every CPU
    /// adapter in the process. Inside Macintosh Volume II (1985), pp. II-57--
    /// II-58.
    pub(crate) launched_app_path: Option<String>,
    pub(crate) resource_manager: SharedProcessResourceManager,
    pub(crate) next_file_ref_num: i16,
    pub(crate) published_catalogue: Option<PublishedVfsCatalogue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PublishedVfsCatalogue {
    files_version: u64,
    resource_files_version: u64,
    directories_revision: u64,
    classic_metadata_ptr: usize,
    classic_metadata_revision: u64,
    dirty_paths: Vec<String>,
}

impl Default for ProcessFileSystemState {
    fn default() -> Self {
        Self {
            files: SharedProcessOpenFiles::default(),
            writable_refnums: SharedProcessValue::default(),
            pending_completions: SharedProcessValue::default(),
            working_directories: SharedProcessValue::default(),
            next_working_directory_ref_num: SharedProcessValue::from_value(32),
            application_working_directory_ref_num: SharedProcessValue::from_value(-1),
            stdio_streams: HashMap::new(),
            vfs_volumes: SharedProcessValue::default(),
            next_vfs_volume_ref_num: SharedProcessValue::from_value(-2),
            vfs_directories: SharedProcessValue::default(),
            next_vfs_dir_id: SharedProcessValue::from_value(0),
            default_dir_id: SharedProcessValue::from_value(0),
            classic_vfs_metadata: SharedProcessValue::default(),
            classic_locked_files: SharedProcessValue::default(),
            classic_next_vfs_file_id: SharedProcessValue::from_value(32),
            classic_next_vfs_timestamp: SharedProcessValue::from_value(1),
            vfs_files: ProcessVfsFileRecords::default(),
            deleted_vfs_file_paths: Vec::new(),
            launched_app_path: None,
            resource_manager: SharedProcessResourceManager::default(),
            next_file_ref_num: 128,
            published_catalogue: None,
        }
    }
}

impl ProcessFileSystemState {
    /// Mutate process-owned Resource Manager state for one serialized
    /// operation without exposing a mutable reference through `DerefMut`.
    pub(crate) fn with_resource_manager_mut<R>(
        &self,
        operation: impl FnOnce(&mut ProcessResourceManagerState) -> R,
    ) -> R {
        self.resource_manager.with_mut(operation)
    }

    #[cfg(test)]
    pub(crate) fn push_resource_file(&self, file: ProcessResourceFileRecord) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.resource_files.push(file);
        });
    }

    #[cfg(test)]
    pub(crate) fn push_vfs_resource_file(&self, file: ProcessVfsResourceFileRecord) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.vfs_resource_files.push(file);
        });
    }

    #[cfg(test)]
    pub(crate) fn push_vfs_resource(&self, resource: ProcessVfsResourceRecord) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.vfs_resources.push(resource);
        });
    }

    #[cfg(test)]
    pub(crate) fn extend_vfs_resources(
        &self,
        resources: impl IntoIterator<Item = ProcessVfsResourceRecord>,
    ) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.vfs_resources.extend(resources);
        });
    }

    fn merge_from(&mut self, source: &mut Self) {
        assert!(
            self.files.is_empty() || source.files.is_empty(),
            "cannot attach two active native File Managers"
        );
        if self.files.is_empty() {
            self.files = std::mem::take(&mut source.files);
        }
        match (&self.launched_app_path, &source.launched_app_path) {
            (Some(target), Some(source)) => assert!(
                target.eq_ignore_ascii_case(source),
                "cannot attach two different launched application paths"
            ),
            (None, Some(_)) => {
                self.launched_app_path = source.launched_app_path.take();
            }
            _ => {}
        }
        if !Rc::ptr_eq(&self.writable_refnums.0, &source.writable_refnums.0) {
            self.writable_refnums
                .extend(source.writable_refnums.take());
        }
        if !Rc::ptr_eq(&self.pending_completions.0, &source.pending_completions.0) {
            self.pending_completions
                .extend(source.pending_completions.take());
        }
        if !Rc::ptr_eq(&self.working_directories.0, &source.working_directories.0) {
            assert!(
                self.working_directories.is_empty()
                    || source.working_directories.is_empty()
                    || *self.working_directories == *source.working_directories,
                "cannot attach two different working-directory registries"
            );
            if self.working_directories.is_empty() {
                let working_directories = source.working_directories.with_mut(std::mem::take);
                self.working_directories
                    .with_mut(|target| *target = working_directories);
            }
        }
        let next_working_directory_ref_num = (*self.next_working_directory_ref_num)
            .max(*source.next_working_directory_ref_num);
        self.next_working_directory_ref_num
            .with_mut(|current| *current = next_working_directory_ref_num);
        if *self.application_working_directory_ref_num == -1 {
            let application_working_directory_ref_num =
                *source.application_working_directory_ref_num;
            self.application_working_directory_ref_num
                .with_mut(|current| *current = application_working_directory_ref_num);
        }
        for (stream, record) in std::mem::take(&mut source.stdio_streams) {
            self.stdio_streams.entry(stream).or_insert(record);
        }

        let target_catalogue_was_pristine =
            process_native_vfs_catalogue_is_pristine(&self.vfs_volumes, &self.vfs_directories);
        if !Rc::ptr_eq(&self.vfs_volumes.0, &source.vfs_volumes.0) {
            for volume in source.vfs_volumes.take() {
                if self.vfs_volumes.iter().any(|existing| {
                    existing.ref_num == volume.ref_num
                        || existing.name.eq_ignore_ascii_case(&volume.name)
                }) {
                    continue;
                }
                self.vfs_volumes.push(volume);
            }
        }
        let source_next_volume_ref_num = *source.next_vfs_volume_ref_num;
        self.next_vfs_volume_ref_num.with_mut(|next_ref_num| {
            *next_ref_num = (*next_ref_num).min(source_next_volume_ref_num);
        });
        if !Rc::ptr_eq(&self.vfs_directories.0, &source.vfs_directories.0) {
            let mut source_directories = source.vfs_directories.take();
            for directory in source_directories.entries {
                if self.vfs_directories.iter().any(|existing| {
                    existing.dir_id == directory.dir_id
                        || existing.path.eq_ignore_ascii_case(&directory.path)
                }) {
                    continue;
                }
                if let Some(layout) = source_directories.layouts.remove(&directory.dir_id) {
                    self.vfs_directories.with_mut(|records| records.set_finder_layout(directory.dir_id, layout));
                }
                self.vfs_directories.push(directory);
            }
        }
        let source_next_dir_id = *source.next_vfs_dir_id;
        self.next_vfs_dir_id
            .with_mut(|next_dir_id| *next_dir_id = (*next_dir_id).max(source_next_dir_id));
        let source_default_dir_id = *source.default_dir_id;
        if *self.default_dir_id == 0
            || (target_catalogue_was_pristine && source_default_dir_id != 0)
        {
            self.default_dir_id
                .with_mut(|default_dir_id| *default_dir_id = source_default_dir_id);
        }

        self.vfs_files.merge_from(&mut source.vfs_files);
        for path in source.deleted_vfs_file_paths.drain(..) {
            if !self
                .deleted_vfs_file_paths
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&path))
            {
                self.deleted_vfs_file_paths.push(path);
            }
        }
        self.next_file_ref_num = self.next_file_ref_num.max(source.next_file_ref_num);

        if !Rc::ptr_eq(&self.classic_vfs_metadata.0, &source.classic_vfs_metadata.0) {
            self.classic_vfs_metadata
                .merge_missing(source.classic_vfs_metadata.take());
        }
        if !Rc::ptr_eq(&self.classic_locked_files.0, &source.classic_locked_files.0) {
            self.classic_locked_files
                .extend(source.classic_locked_files.take());
        }
        let source_next_file_id = *source.classic_next_vfs_file_id;
        self.classic_next_vfs_file_id
            .with_mut(|next_file_id| *next_file_id = (*next_file_id).max(source_next_file_id));
        let source_next_timestamp = *source.classic_next_vfs_timestamp;
        self.classic_next_vfs_timestamp.with_mut(|next_timestamp| {
            *next_timestamp = (*next_timestamp).max(source_next_timestamp);
        });
        source
            .resource_manager
            .attach_to(&self.resource_manager);
        self.published_catalogue = None;
    }

    fn detached_vfs_snapshot(&self) -> Self {
        let mut snapshot = Self::default();
        snapshot.vfs_volumes = self.vfs_volumes.clone();
        snapshot.next_vfs_volume_ref_num = self.next_vfs_volume_ref_num.clone();
        snapshot.vfs_directories = self.vfs_directories.clone();
        snapshot.next_vfs_dir_id = self.next_vfs_dir_id.clone();
        snapshot.default_dir_id = self.default_dir_id.clone();
        snapshot.classic_vfs_metadata = self.classic_vfs_metadata.clone();
        snapshot.classic_locked_files = self.classic_locked_files.clone();
        snapshot.classic_next_vfs_file_id = self.classic_next_vfs_file_id.clone();
        snapshot.classic_next_vfs_timestamp = self.classic_next_vfs_timestamp.clone();
        snapshot.vfs_files = self.vfs_files.clone();
        snapshot.launched_app_path = self.launched_app_path.clone();
        let vfs_resource_files = self.vfs_resource_files.clone();
        snapshot.resource_manager.with_mut(|resource_manager| {
            resource_manager.vfs_resource_files = vfs_resource_files;
        });
        snapshot
    }

    #[cfg(test)]
    pub(crate) fn with_resources(
        self,
        resource_files: Vec<ProcessResourceFileRecord>,
        vfs_resource_files: Vec<ProcessVfsResourceFileRecord>,
        vfs_resources: Vec<ProcessVfsResourceRecord>,
    ) -> Self {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.resource_files = resource_files;
            resource_manager
                .vfs_resource_files
                .replace(vfs_resource_files);
            resource_manager.vfs_resources.replace(vfs_resources);
        });
        self
    }

    /// Mirror native file records into the classic path indexes.
    ///
    /// Directory and volume records are canonical process-owned records and
    /// therefore do not participate in this compatibility pass. Files (1992),
    /// pp. 2-27--2-29 and 2-85.
    pub(crate) fn publish_native_vfs_catalogue(&mut self) {
        // This runs after every execution slice, so skip the full directory
        // index and file scan when neither the file tables nor the directory
        // list changed since the previous publish and no deletions are queued.
        let files_version = self.vfs_files.version();
        let resource_files_version = self.vfs_resource_files.version();
        let directories_revision = self.vfs_directories.revision();
        let classic_metadata_ptr = Rc::as_ptr(&self.classic_vfs_metadata.0) as usize;
        let classic_metadata_revision = self.classic_vfs_metadata.revision;
        if self.deleted_vfs_file_paths.is_empty() {
            if let Some(published) = self.published_catalogue.as_mut() {
                if published.files_version == files_version
                    && published.resource_files_version == resource_files_version
                    && published.directories_revision == directories_revision
                    && published.classic_metadata_ptr == classic_metadata_ptr
                    && published.classic_metadata_revision == classic_metadata_revision
                {
                    if !published.dirty_paths.is_empty() {
                        self.classic_next_vfs_timestamp.with_mut(|next_timestamp| {
                            self.classic_vfs_metadata.with_mut(|metadata| {
                                for path in &published.dirty_paths {
                                    if let Some(entry) = metadata.get_mut(path) {
                                        entry.modified_date = *next_timestamp;
                                        *next_timestamp = next_timestamp.saturating_add(1);
                                    }
                                }
                            });
                        });
                    }
                    published.classic_metadata_revision = self.classic_vfs_metadata.revision;
                    return;
                }
            }
        }
        // Look parents up in one case-folded index rather than scanning every
        // directory per file.
        let parent_dir_ids = process_vfs_parent_dir_index(&self.vfs_directories);
        let mut parent_key = String::new();
        // Records from one folder are usually adjacent, so remember the last
        // parent looked up and skip the index for a repeat of it.
        let mut last_parent: Option<(&str, u32)> = None;
        let mut dirty_paths = Vec::new();
        // Publication needs metadata only; cloning records copies their fork bytes.
        let files = self.vfs_files.iter().map(|file| {
            (
                file.path.as_str(),
                file.file_type,
                file.creator,
                file.finder_flags,
                file.dirty,
            )
        });
        let resource_files = self.vfs_resource_files.iter().map(|file| {
            (
                file.path.as_str(),
                file.file_type,
                file.creator,
                file.finder_flags,
                file.dirty,
            )
        });
        self.classic_next_vfs_file_id.with_mut(|next_file_id| {
            self.classic_next_vfs_timestamp.with_mut(|next_timestamp| {
                self.classic_vfs_metadata.with_mut(|metadata| {
                    for (path, file_type, creator, finder_flags, dirty) in
                        files.chain(resource_files)
                    {
                        if path.is_empty() {
                            continue;
                        }
                        if dirty {
                            dirty_paths.push(path.to_string());
                        }
                        let parent_path = process_vfs_parent_path(path);
                        let parent_dir_id = match last_parent {
                            Some((last_path, dir_id)) if last_path == parent_path => dir_id,
                            _ => {
                                let dir_id = process_vfs_dir_id(
                                    &parent_dir_ids,
                                    &mut parent_key,
                                    parent_path,
                                );
                                last_parent = Some((parent_path, dir_id));
                                dir_id
                            }
                        };
                        publish_native_vfs_metadata(
                            metadata,
                            next_file_id,
                            next_timestamp,
                            path,
                            parent_dir_id,
                            file_type,
                            creator,
                            finder_flags,
                            dirty,
                        );
                    }
                });
            });
        });
        let deleted_paths = self.deleted_vfs_file_paths.clone();
        for path in deleted_paths {
            // Delete removes the native records immediately. A queued host
            // notification must not delete a replacement created at that path.
            // Inside Macintosh: Files (1992), "FSpDelete": both forks are deleted.
            if self
                .vfs_files
                .iter()
                .any(|file| file.dirty && file.path.eq_ignore_ascii_case(&path))
                || self
                    .vfs_resource_files
                    .iter()
                    .any(|file| file.dirty && file.path.eq_ignore_ascii_case(&path))
            {
                continue;
            }

            self.vfs_files.data_forks.remove(&path);
            self.vfs_files
                .records
                .retain(|file| !file.path.eq_ignore_ascii_case(&path));
            self.with_resource_manager_mut(|resource_manager| {
                resource_manager
                    .vfs_resource_files
                    .resource_forks
                    .remove(&path);
                resource_manager
                    .vfs_resource_files
                    .records
                    .retain(|file| !file.path.eq_ignore_ascii_case(&path));
            });
            self.classic_vfs_metadata.remove(&path);
            self.classic_locked_files.remove(&path);
        }
        self.published_catalogue = self.deleted_vfs_file_paths.is_empty().then(|| {
            PublishedVfsCatalogue {
                files_version: self.vfs_files.version(),
                resource_files_version: self.vfs_resource_files.version(),
                directories_revision,
                classic_metadata_ptr: Rc::as_ptr(&self.classic_vfs_metadata.0) as usize,
                classic_metadata_revision: self.classic_vfs_metadata.revision,
                dirty_paths,
            }
        });
    }

    pub(crate) fn publish_classic_vfs_metadata(&mut self, path: &str) {
        let Some(metadata) = self.classic_vfs_metadata.get(path).copied() else {
            return;
        };
        if self
            .vfs_directories
            .iter()
            .any(|directory| directory.path.eq_ignore_ascii_case(path))
        {
            return;
        }
        if let Some(data) = self.vfs_files.data_forks.get_shared(path) {
            let data = data.shared_handle();
            if let Some(file) = self
                .vfs_files
                .iter_mut()
                .find(|file| file.path.eq_ignore_ascii_case(path))
            {
                file.creator = metadata.creator;
                file.file_type = metadata.file_type;
                file.finder_flags = metadata.finder_flags;
            } else {
                self.vfs_files.push(ProcessVfsFileRecord {
                    path: path.to_string(),
                    data,
                    creator: metadata.creator,
                    file_type: metadata.file_type,
                    finder_flags: metadata.finder_flags,
                    dirty: false,
                });
            }
        }
        self.with_resource_manager_mut(|resource_manager| {
            if let Some(data) = resource_manager
                .vfs_resource_files
                .resource_forks
                .get_shared(path)
            {
                let data = data.shared_handle();
                if let Some(file) = resource_manager
                    .vfs_resource_files
                    .iter_mut()
                    .find(|file| file.path.eq_ignore_ascii_case(path))
                {
                    file.creator = metadata.creator;
                    file.file_type = metadata.file_type;
                    file.finder_flags = metadata.finder_flags;
                } else {
                    resource_manager.vfs_resource_files.push(
                        ProcessVfsResourceFileRecord {
                            path: path.to_string(),
                            creator: metadata.creator,
                            file_type: metadata.file_type,
                            finder_flags: metadata.finder_flags,
                            resource_len: data.len() as u32,
                            raw_data: Some(data),
                            map_attrs: 0,
                            dirty: false,
                        },
                    );
                }
            }
        });
    }

    pub(crate) fn remove_classic_vfs_path(&mut self, path: &str) {
        let prefix = format!("{path}/");
        self.vfs_files.retain(|file| {
            !file.path.eq_ignore_ascii_case(path)
                && !file
                    .path
                    .to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
        });
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.vfs_resource_files.retain(|file| {
                !file.path.eq_ignore_ascii_case(path)
                    && !file
                        .path
                        .to_ascii_lowercase()
                        .starts_with(&prefix.to_ascii_lowercase())
            });
        });
        self.vfs_directories.retain(|directory| {
            !directory.path.eq_ignore_ascii_case(path)
                && !directory
                    .path
                    .to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
        });
    }
}

/// Directory IDs keyed by ASCII-lowercased path. Where several directories
/// match one path case-insensitively, the first in table order wins, as a
/// linear `eq_ignore_ascii_case` search would find.
fn process_vfs_parent_dir_index(directories: &[ProcessVfsDirectory]) -> HashMap<String, u32> {
    let mut index = HashMap::with_capacity(directories.len());
    for directory in directories {
        index
            .entry(directory.path.to_ascii_lowercase())
            .or_insert(directory.dir_id);
    }
    index
}

fn process_vfs_parent_path(path: &str) -> &str {
    path.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("")
}

fn process_vfs_parent_dir_id(
    parent_dir_ids: &HashMap<String, u32>,
    key: &mut String,
    path: &str,
) -> u32 {
    process_vfs_dir_id(parent_dir_ids, key, process_vfs_parent_path(path))
}

fn process_vfs_dir_id(
    parent_dir_ids: &HashMap<String, u32>,
    key: &mut String,
    parent_path: &str,
) -> u32 {
    key.clear();
    key.push_str(parent_path);
    key.make_ascii_lowercase();
    parent_dir_ids.get(key.as_str()).copied().unwrap_or(2)
}

#[allow(clippy::too_many_arguments)]
fn publish_native_vfs_metadata(
    metadata: &mut HashMap<String, ProcessVfsMetadata>,
    next_file_id: &mut u32,
    next_timestamp: &mut u32,
    path: &str,
    parent_dir_id: u32,
    file_type: u32,
    creator: u32,
    finder_flags: u16,
    touch: bool,
) {
    // Look up before inserting: almost every call finds an existing entry, and
    // `entry` would allocate an owned key for each one.
    if let Some(entry) = metadata.get_mut(path) {
        entry.parent_dir_id = parent_dir_id;
        entry.file_type = file_type;
        entry.creator = creator;
        entry.finder_flags = finder_flags;
        if touch {
            entry.modified_date = *next_timestamp;
            *next_timestamp = next_timestamp.saturating_add(1);
        }
        return;
    }
    let timestamp = *next_timestamp;
    let file_id = *next_file_id;
    *next_file_id = next_file_id.saturating_add(1);
    *next_timestamp = next_timestamp.saturating_add(1);
    let mut modified_date = timestamp;
    if touch {
        modified_date = *next_timestamp;
        *next_timestamp = next_timestamp.saturating_add(1);
    }
    metadata.insert(
        path.to_string(),
        ProcessVfsMetadata {
            finder_location_and_folder: [0; 6],
            backup_date: 0,
            extended_finder_info: [0; 16],
            file_id,
            parent_dir_id,
            file_type,
            creator,
            finder_flags,
            created_date: timestamp,
            modified_date,
        },
    );
}

impl std::ops::Deref for ProcessFileSystemState {
    type Target = ProcessResourceManagerState;

    fn deref(&self) -> &Self::Target {
        &self.resource_manager
    }
}

/// Shared attachment handle for process-owned file and resource managers.
///
/// A normal clone is deliberately detached so cloning a loaded application
/// cannot couple two processes. `attach_to` is the only operation that shares
/// state, and the runner serializes every attached adapter access.
#[derive(Debug)]
pub(crate) struct SharedProcessFileSystem(Rc<UnsafeCell<ProcessFileSystemState>>);

/// Detached-by-default shared storage for one process manager collection.
///
/// Ordinary clones are snapshots so cloning a dispatcher cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
#[derive(Debug)]
pub struct SharedProcessValue<T>(Rc<UnsafeCell<T>>);

macro_rules! impl_shared_process_value {
    ($wrapper:ident, $inner:ty) => {
        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn from_value(value: $inner) -> Self {
                Self(SharedProcessValue::from_value(value))
            }

            pub(crate) fn shared_handle(&self) -> Self {
                Self(self.0.shared_handle())
            }

            pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
                self.0.ptr_eq(&other.0)
            }

            pub(crate) fn with_ref<R>(&self, operation: impl FnOnce(&$inner) -> R) -> R {
                self.0.with_ref(operation)
            }

            pub(crate) fn with_mut<R>(&self, operation: impl FnOnce(&mut $inner) -> R) -> R {
                self.0.with_mut(operation)
            }
        }
    };
    ($wrapper:ident, $inner:ty, attach_to: $is_pristine:expr) => {
        impl_shared_process_value!($wrapper, $inner);

        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn attach_to(&mut self, process_state: &Self) {
                self.0.attach_to(&process_state.0, $is_pristine);
            }

            pub(crate) fn is_pristine(&self) -> bool {
                self.with_ref($is_pristine)
            }
        }
    };
    ($wrapper:ident, $inner:ty, attach_to_copy: $is_pristine:expr) => {
        impl_shared_process_value!($wrapper, $inner);

        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn attach_to(&mut self, process_state: &Self) {
                self.0.attach_copy_to(&process_state.0, $is_pristine);
            }

            pub(crate) fn is_pristine(&self) -> bool {
                self.with_ref($is_pristine)
            }
        }
    };
    ($wrapper:ident, $inner:ty, attach_copy_to: $is_pristine:expr) => {
        impl_shared_process_value!($wrapper, $inner);

        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn attach_copy_to(&mut self, process_state: &Self) {
                self.0.attach_copy_to(&process_state.0, $is_pristine);
            }

            pub(crate) fn is_pristine(&self) -> bool {
                self.with_ref($is_pristine)
            }
        }
    };
}

macro_rules! impl_shared_process_partial_eq {
    ($wrapper:ident, $inner:ty) => {
        impl PartialEq<$inner> for $wrapper {
            fn eq(&self, other: &$inner) -> bool {
                self.with_ref(|value| value == other)
            }
        }

        impl PartialEq<&$inner> for $wrapper {
            fn eq(&self, other: &&$inner) -> bool {
                self.with_ref(|value| value == *other)
            }
        }

        impl PartialEq<$wrapper> for $inner {
            fn eq(&self, other: &$wrapper) -> bool {
                other.with_ref(|value| self == value)
            }
        }

        impl PartialEq<$wrapper> for &$inner {
            fn eq(&self, other: &$wrapper) -> bool {
                other.with_ref(|value| *self == value)
            }
        }
    };
}

macro_rules! impl_shared_process_u32_handle {
    ($wrapper:ident) => {
        impl Default for $wrapper {
            fn default() -> Self {
                Self::from_value(0)
            }
        }

        impl std::ops::Deref for $wrapper {
            type Target = u32;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl_shared_process_partial_eq!($wrapper, u32);

        impl std::fmt::Display for $wrapper {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "0x{:08X}", self.get())
            }
        }

        impl_shared_process_value!($wrapper, u32, attach_copy_to: |value| *value == 0);

        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn activate_copy_to(&mut self, process_state: &Self) {
                self.0.activate_copy_to(&process_state.0);
            }

            pub(crate) fn get(&self) -> u32 {
                self.with_ref(|value| *value)
            }

            pub(crate) fn set(&self, value: u32) {
                self.with_mut(|slot| *slot = value);
            }

            pub(crate) fn replace(&self, value: u32) -> u32 {
                self.with_mut(|slot| {
                    let previous = *slot;
                    *slot = value;
                    previous
                })
            }

            pub(crate) fn clear(&self) {
                self.set(0);
            }

            pub(crate) fn is_null(&self) -> bool {
                self.get() == 0
            }

            pub(crate) fn is_valid(&self) -> bool {
                self.get() != 0
            }

            pub(crate) fn snapshot(&self) -> u32 {
                self.get()
            }
        }
    };
}

macro_rules! impl_shared_process_task_vec {
    ($wrapper:ident, $item:ty) => {
        #[allow(dead_code)]
        impl $wrapper {
            pub(crate) fn from_value(tasks: Vec<$item>) -> Self {
                Self(SharedProcessValue::from_value(tasks))
            }

            pub(crate) fn shared_handle(&self) -> Self {
                Self(self.0.shared_handle())
            }

            pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
                self.0.ptr_eq(&other.0)
            }

            pub(crate) fn with_ref<R>(&self, operation: impl FnOnce(&[$item]) -> R) -> R {
                self.0.with_ref(|tasks| operation(tasks.as_slice()))
            }

            pub(crate) fn with_mut<R>(&self, operation: impl FnOnce(&mut Vec<$item>) -> R) -> R {
                self.0.with_mut(operation)
            }

            pub(crate) fn attach_to(&mut self, process_state: &Self) {
                self.0.attach_to(&process_state.0, |tasks| tasks.is_empty());
            }

            pub(crate) fn is_pristine(&self) -> bool {
                self.with_ref(|tasks| tasks.is_empty())
            }

            pub(crate) fn is_empty(&self) -> bool {
                self.with_ref(|tasks| tasks.is_empty())
            }

            pub(crate) fn len(&self) -> usize {
                self.with_ref(|tasks| tasks.len())
            }

            pub(crate) fn push(&self, task: $item) {
                self.with_mut(|tasks| tasks.push(task));
            }

            pub(crate) fn extend<I>(&self, tasks: I)
            where
                I: IntoIterator<Item = $item>,
            {
                self.with_mut(|installed| installed.extend(tasks));
            }

            pub(crate) fn clear(&self) {
                self.with_mut(|tasks| tasks.clear());
            }

            pub(crate) fn snapshot(&self) -> Vec<$item> {
                self.with_ref(|tasks| tasks.to_vec())
            }
        }
    };
}

/// Detached-by-default attachment handle for process-owned Resource Manager bookkeeping.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh Volume I (1985), pp. I-113--I-126.
#[derive(Clone, Debug, Default)]
pub struct SharedProcessResourceManager(
    SharedProcessValue<ProcessResourceManagerState>,
);

impl std::ops::Deref for SharedProcessResourceManager {
    type Target = ProcessResourceManagerState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl_shared_process_value!(SharedProcessResourceManager, ProcessResourceManagerState);

#[allow(dead_code)]
impl SharedProcessResourceManager {
    pub(crate) fn attach_to(&mut self, target: &Self) {
        if self.ptr_eq(target) {
            return;
        }
        // SAFETY: adapters attach before being exposed through the runner,
        // and the target allocation must stay stable because its nested fork
        // maps may already be shared with the classic dispatcher.
        unsafe {
            (&mut *target.0.0.get()).merge_from(&mut *self.0.0.get());
        }
        self.0 = target.0.shared_handle();
    }

    pub(crate) fn attach_resource_manager_to(&mut self, target: &Self) {
        self.attach_to(target);
    }

    pub(crate) fn is_pristine(&self) -> bool {
        self.with_ref(ProcessResourceManagerState::is_pristine)
    }
}
/// Detached-by-default attachment handle for Resource Manager policy switches.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessResourcePolicy(SharedProcessValue<ProcessResourcePolicyState>);
/// Detached-by-default attachment handle for process-owned display color tables.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_copy_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedProcessDisplayClut(SharedProcessValue<[[u16; 3]; 256]>);

impl Default for SharedProcessDisplayClut {
    fn default() -> Self {
        Self::from_value(standard_mac_8bpp_clut())
    }
}

impl std::ops::Deref for SharedProcessDisplayClut {
    type Target = [[u16; 3]; 256];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl_shared_process_partial_eq!(SharedProcessDisplayClut, [[u16; 3]; 256]);

/// Detached-by-default attachment handle for the process-owned QuickDraw error code.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_copy_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-94--4-95.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedProcessQuickDrawError(SharedProcessValue<i16>);

impl Default for SharedProcessQuickDrawError {
    fn default() -> Self {
        Self::from_value(0)
    }
}

impl std::ops::Deref for SharedProcessQuickDrawError {
    type Target = i16;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl_shared_process_partial_eq!(SharedProcessQuickDrawError, i16);

impl std::fmt::Display for SharedProcessQuickDrawError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.get())
    }
}

impl_shared_process_value!(SharedProcessQuickDrawError, i16, attach_copy_to: |value| *value == 0);

#[allow(dead_code)]
impl SharedProcessQuickDrawError {
    pub(crate) fn get(&self) -> i16 {
        self.with_ref(|error| *error)
    }

    pub(crate) fn set(&self, error: i16) {
        self.with_mut(|e| *e = error);
    }

    pub(crate) fn replace(&self, error: i16) -> i16 {
        self.with_mut(|e| {
            let previous = *e;
            *e = error;
            previous
        })
    }

    pub(crate) fn is_ok(&self) -> bool {
        self.get() == 0
    }

    pub(crate) fn is_err(&self) -> bool {
        self.get() != 0
    }

    pub(crate) fn clear(&self) {
        self.set(0);
    }
}

/// Detached-by-default attachment handle for process-owned sound playback and channels.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedProcessSoundManager(SharedProcessValue<SoundManager>);

impl std::ops::Deref for SharedProcessSoundManager {
    type Target = SoundManager;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
/// Detached-by-default attachment handle for process-owned Collection Manager state.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedProcessCollectionManager(
    SharedProcessValue<ProcessCollectionManagerState>,
);

impl std::ops::Deref for SharedProcessCollectionManager {
    type Target = ProcessCollectionManagerState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
/// Drag records and callback descriptions share only through explicit process
/// attachment. Ordinary clones remain detached snapshots.
#[derive(Clone, Debug, Default)]
pub(crate) struct SharedProcessDragManager(SharedProcessValue<DragManager>);

impl_shared_process_value!(SharedProcessDragManager, DragManager, attach_to: DragManager::is_pristine);

#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessCursorState(SharedProcessValue<ProcessCursorState>);
/// Host pacing snapshot for the wrapping Macintosh clock.
///
/// Guest-visible time lives in the low-memory `Ticks` bytes. This process
/// value is retained only so host scheduling and callback bookkeeping can
/// share the most recently observed guest value across CPU adapters; it is
/// never a competing source of guest time. Inside Macintosh Volume I (1985),
/// p. I-260; Volume II (1985), pp. II-349--II-350.
#[derive(Debug)]
pub(crate) struct SharedProcessTickState(Rc<Cell<u32>>);

impl Default for SharedProcessTickState {
    fn default() -> Self {
        Self::from_value(0)
    }
}

impl Clone for SharedProcessTickState {
    fn clone(&self) -> Self {
        self.detached_snapshot()
    }
}

impl PartialEq for SharedProcessTickState {
    fn eq(&self, other: &Self) -> bool {
        self.current_tick() == other.current_tick()
    }
}

impl Eq for SharedProcessTickState {}

impl SharedProcessTickState {
    pub(crate) fn from_value(tick: u32) -> Self {
        Self(Rc::new(Cell::new(tick)))
    }

    /// Copy the current host-pacing value into an independent process snapshot.
    pub(crate) fn detached_snapshot(&self) -> Self {
        Self::from_value(self.current_tick())
    }

    /// Share the same process clock projection with another serialized adapter.
    pub(crate) fn shared_handle(&self) -> Self {
        Self(Rc::clone(&self.0))
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Import the guest-visible low-memory value into the host pacing
    /// snapshot for the architecture-neutral `TickCount` operation.
    /// `Ticks` is writable guest state, so a direct store must be observed by
    /// the next Toolbox trap or native import. Both ABI adapters call this
    /// operation rather than implementing their own TickCount semantics; the
    /// low-memory bytes remain authoritative after the observation.
    ///
    /// The value is the number of ticks since startup as exposed by the
    /// low-memory `Ticks` global. Macintosh Toolbox Essentials (1992),
    /// pp. 2-111--2-112; Inside Macintosh Volume I (1985), p. I-260.
    pub(crate) fn read_tick_count(&self, guest_ticks: u32) -> u32 {
        self.set_tick(guest_ticks);
        guest_ticks
    }

    /// Read the host pacing snapshot as a copied scalar. A Mixed Mode
    /// callback may enter the other adapter after this operation returns.
    pub(crate) fn current_tick(&self) -> u32 {
        self.0.get()
    }

    /// Set the process clock for an explicit runner/launch synchronization.
    /// Ordinary native slice teardown must use `publish_tick` so a stale
    /// snapshot cannot regress a callback's newer value.
    pub(crate) fn set_tick(&self, tick: u32) {
        self.0.set(tick);
    }

    /// Publish a candidate clock value without allowing an older native
    /// snapshot to move process time backwards. Wrapping subtraction follows
    /// the Event Manager's documented tick arithmetic: a candidate less than
    /// half the u32 space ahead is newer, including MAX-to-zero wraparound.
    /// Inside Macintosh Volume I (1985), p. I-260.
    pub(crate) fn publish_tick(&self, candidate: u32) -> u32 {
        let current = self.current_tick();
        let delta = candidate.wrapping_sub(current);
        if delta != 0 && delta < 0x8000_0000 {
            self.set_tick(candidate);
            candidate
        } else {
            current
        }
    }

    /// Advance process time by a wrapping number of ticks.
    pub(crate) fn advance_ticks(&self, ticks: u32) -> u32 {
        let current = self.current_tick().wrapping_add(ticks);
        self.set_tick(current);
        current
    }
}
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessEventQueue(SharedProcessValue<EventQueue>);
/// Detached-by-default attachment handle for Menu Manager tracking state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessMenuTracking(crate::guest_call::SharedMenuTracking);
#[derive(Clone, Default)]
pub(crate) struct SharedProcessWindowList(SharedProcessValue<ProcessWindowListState>);

#[derive(Clone, Default)]
struct ProcessWindowListState {
    windows: Vec<u32>,
    classes: HashMap<u32, u32>,
    // Caller-owned DialogRecords end at byte 170. Their manager-private
    // tail lives in separately owned scratch, shared across CPU adapters.
    caller_dialog_private_storage: HashMap<u32, u32>,
    // The dctb GetNewDialog installed for a dialog, as SetWinColor records
    // it in the AuxWin list: it follows the window, not its windowKind,
    // which applications may change after creation.
    dialog_color_tables: HashMap<u32, u32>,
    // The WCTab SetWinColor installed for a color window. A WindowRecord
    // or CWindowRecord is 156 bytes (Inside Macintosh Volume V, p. V-200)
    // and its color table lives in the AuxWinRec list, so nothing in the
    // record itself, which may be caller-owned storage, holds it.
    window_color_tables: HashMap<u32, u32>,
    // The window definition ID each window was created with: its WDEF's
    // resource ID and variation code (Macintosh Toolbox Essentials (1992),
    // p. 4-120). Under 32-bit addressing the Window Manager keeps the
    // variation code outside the window record, whose windowDefProc field
    // holds only the definition's handle (same page). 68K and PowerPC
    // callers read the same entry, whichever adapter created the window.
    proc_ids: HashMap<u32, i16>,
    // The windowDefProc handle the Window Manager allocated for a window it
    // created (a standard definition's shim). Disposal frees this handle,
    // not whatever the application has since stored in the field.
    owned_def_procs: HashMap<u32, u32>,
}
pub(crate) struct SharedProcessInputState(SharedProcessValue<ProcessInputState>);
/// Detached-by-default attachment handle for Time Manager tasks.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Processes (1994), pp. 3-6--3-22.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedProcessTimerTasks(SharedProcessValue<Vec<ProcessTimerTask>>);

impl std::ops::Deref for SharedProcessTimerTasks {
    type Target = [ProcessTimerTask];

    fn deref(&self) -> &Self::Target {
        self.0.as_slice()
    }
}

/// Detached-by-default attachment handle for Vertical Retrace Manager tasks.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Processes (1994), pp. 4-6--4-12.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedProcessVblTasks(SharedProcessValue<Vec<ProcessVblTask>>);

impl std::ops::Deref for SharedProcessVblTasks {
    type Target = Vec<ProcessVblTask>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessCallbackScheduling(SharedProcessValue<ProcessCallbackScheduling>);
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessMixedModeM68kState(SharedProcessValue<ProcessMixedModeM68kState>);
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessScrapState(SharedProcessValue<ProcessScrapState>);
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessControlManager(SharedProcessValue<ProcessControlManagerState>);
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessListManager(SharedProcessValue<ProcessListManagerState>);
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessTextEditManager(SharedProcessValue<ProcessTextEditManagerState>);
/// Detached-by-default attachment handle for Dialog Manager `ParamText` slots.
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessDialogText(SharedProcessValue<[Vec<u8>; 4]>);
/// Detached-by-default attachment handle for display gamma transfer state.
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessDisplayGamma(SharedProcessValue<ProcessDisplayGammaState>);

/// Launch-time AppleEvent state owned by the emulated process rather than by
/// either CPU gateway. The Event Manager's high-level-event awareness comes
/// from the application's `SIZE` resource, while the one-shot bit prevents
/// both attached gateways from manufacturing a second `kAEOpenApplication`.
/// Inside Macintosh: Toolbox Essentials (1992), pp. 2-30--2-32 and 5-90.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessAppleEventLaunchState {
    high_level_event_aware: bool,
    open_application_event_sent: bool,
    open_application_event_delivered: bool,
    outstanding_open_application_event: bool,
}

/// Semantic contents of an Apple Event Manager descriptor. Guest `AEDesc`
/// records only contain a type and a handle; structured list, record, and
/// event contents belong to the process and must survive crossings between
/// the classic and native CPU gateways.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessAeDescriptor {
    /// Apple-event attributes are distinct from parameter and record fields.
    pub(crate) attributes: HashMap<u32, ProcessAeDescriptor>,
    pub(crate) desc_type: u32,
    pub(crate) data: Vec<u8>,
    pub(crate) fields: HashMap<u32, ProcessAeDescriptor>,
    pub(crate) items: Vec<(u32, ProcessAeDescriptor)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessSyntheticAppleEvent {
    pub(crate) event_class: u32,
    pub(crate) event_id: u32,
    pub(crate) params: HashMap<u32, ProcessAeDescriptor>,
    pub(crate) items: Vec<(u32, ProcessAeDescriptor)>,
}

/// One process's descriptor records and handle-keyed structured backing.
/// The handle index is deliberately distinct from the record-address index:
/// applications routinely copy an `AEDesc` by value and expect both records
/// to observe later list/record mutations through the shared data handle.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessAppleEventDescriptors {
    pub(crate) events: HashMap<u32, ProcessSyntheticAppleEvent>,
    pub(crate) descriptors: HashMap<u32, ProcessAeDescriptor>,
    pub(crate) backing: HashMap<u32, ProcessAeDescriptor>,
}
impl ProcessAppleEventDescriptors {
    pub(crate) fn is_pristine(&self) -> bool {
        self.events.is_empty() && self.descriptors.is_empty() && self.backing.is_empty()
    }
}

/// Detached-by-default attachment handle for process-owned Apple Event descriptor records.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Interapplication Communication (1993), pp. 3-6--3-18.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessAppleEventDescriptors(
    SharedProcessValue<ProcessAppleEventDescriptors>,
);

impl std::ops::Deref for SharedProcessAppleEventDescriptors {
    type Target = ProcessAppleEventDescriptors;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl ProcessAppleEventLaunchState {
    pub(crate) fn is_pristine(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct SharedProcessAppleEventLaunchState(
    SharedProcessValue<ProcessAppleEventLaunchState>,
);

/// Detached-by-default attachment handle for process-owned QuickDraw operation colors.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedProcessQuickDrawOpColors(
    SharedProcessValue<HashMap<u32, (u16, u16, u16)>>,
);

impl_shared_process_value!(
    SharedProcessQuickDrawOpColors,
    HashMap<u32, (u16, u16, u16)>,
    attach_to: HashMap::is_empty
);

#[allow(dead_code)]
impl SharedProcessQuickDrawOpColors {
    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|colors| colors.is_empty())
    }

    pub(crate) fn len(&self) -> usize {
        self.with_ref(|colors| colors.len())
    }

    /// Read one Color QuickDraw operation color without exposing a reference
    /// into the process-owned map to adapter code. This keeps any mutable
    /// borrow inside the individual operation, so a Mixed Mode callback can
    /// safely enter the other attached adapter afterwards.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn quickdraw_op_color(&self, port: u32) -> Option<(u16, u16, u16)> {
        self.with_ref(|colors| colors.get(&port).copied())
    }

    /// Update one process-owned Color QuickDraw operation color while keeping
    /// the UnsafeCell borrow scoped to this statement.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn set_quickdraw_op_color(&self, port: u32, color: (u16, u16, u16)) {
        self.with_mut(|colors| {
            colors.insert(port, color);
        });
    }

    /// Drop a disposed port's fallback operation color.
    pub(crate) fn remove_quickdraw_op_color(&self, port: u32) {
        self.with_mut(|colors| {
            colors.remove(&port);
        });
    }

    pub(crate) fn clear(&self) {
        self.with_mut(|colors| {
            colors.clear();
        });
    }
}


/// Default HiliteRGB used when a color graphics port has not received a
/// HiliteColor call. The selected-list green matches the System 7.5.3
/// BasiliskII reference used by the QuickDraw HLE.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
pub(crate) const DEFAULT_QUICKDRAW_HILITE_COLOR: (u16, u16, u16) = (0x0000, 0x8000, 0x0000);

/// Detached-by-default attachment handle for process-owned QuickDraw highlight colors.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_to`, under the same
/// serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedProcessQuickDrawHiliteColors(
    SharedProcessValue<HashMap<u32, (u16, u16, u16)>>,
);

impl_shared_process_value!(
    SharedProcessQuickDrawHiliteColors,
    HashMap<u32, (u16, u16, u16)>,
    attach_to: HashMap::is_empty
);

#[allow(dead_code)]
impl SharedProcessQuickDrawHiliteColors {
    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|colors| colors.is_empty())
    }

    pub(crate) fn len(&self) -> usize {
        self.with_ref(|colors| colors.len())
    }

    /// Read one Color QuickDraw highlight color without exposing a reference
    /// into the process-owned map to adapter code.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn quickdraw_hilite_color(&self, port: u32) -> Option<(u16, u16, u16)> {
        self.with_ref(|colors| colors.get(&port).copied())
    }

    /// Update one process-owned Color QuickDraw highlight color while keeping
    /// the UnsafeCell borrow scoped to this statement.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn set_quickdraw_hilite_color(&self, port: u32, color: (u16, u16, u16)) {
        self.with_mut(|colors| {
            colors.insert(port, color);
        });
    }

    /// Drop a disposed port's fallback highlight color.
    pub(crate) fn remove_quickdraw_hilite_color(&self, port: u32) {
        self.with_mut(|colors| {
            colors.remove(&port);
        });
    }

    pub(crate) fn clear(&self) {
        self.with_mut(|colors| {
            colors.clear();
        });
    }
}

/// Detached-by-default attachment handle for process-owned QuickDraw pixel-state bits.
///
/// Guest PixMap bytes are process-memory-backed, while geometry, allocation,
/// rendering, and device records remain adapter-local; only the QuickDraw
/// state bits that `GetPixelsState` and `SetPixelsState` expose cross the
/// adapter boundary. Inside Macintosh: Imaging With QuickDraw (1994), pp.
/// 6-30--6-38.
#[derive(Clone, Debug, Default)]
struct ProcessQuickDrawPixelStateStore {
    states: HashMap<u32, u32>,
    revision: u64,
    synced_mirror_revision: u64,
    synced_mirror_signature: Option<u64>,
}

impl PartialEq for ProcessQuickDrawPixelStateStore {
    fn eq(&self, other: &Self) -> bool {
        self.states == other.states
    }
}

impl Eq for ProcessQuickDrawPixelStateStore {}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedProcessQuickDrawPixelStates(
    SharedProcessValue<ProcessQuickDrawPixelStateStore>,
);

#[allow(dead_code)]
impl SharedProcessQuickDrawPixelStates {
    pub(crate) fn from_value(states: HashMap<u32, u32>) -> Self {
        let revision = u64::from(!states.is_empty());
        Self(SharedProcessValue::from_value(
            ProcessQuickDrawPixelStateStore {
                states,
                revision,
                synced_mirror_revision: 0,
                synced_mirror_signature: None,
            },
        ))
    }

    pub(crate) fn shared_handle(&self) -> Self {
        Self(self.0.shared_handle())
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }

    pub(crate) fn with_ref<R>(&self, operation: impl FnOnce(&HashMap<u32, u32>) -> R) -> R {
        self.0.with_ref(|store| operation(&store.states))
    }

    pub(crate) fn with_mut<R>(&self, operation: impl FnOnce(&mut HashMap<u32, u32>) -> R) -> R {
        self.0.with_mut(|store| {
            store.revision = store.revision.wrapping_add(1);
            operation(&mut store.states)
        })
    }

    pub(crate) fn mirrors_match(&self, signature: u64) -> bool {
        self.0.with_ref(|store| {
            store.synced_mirror_revision == store.revision
                && store.synced_mirror_signature == Some(signature)
        })
    }

    pub(crate) fn record_synced_mirrors(&self, signature: u64) {
        self.0.with_mut(|store| {
            store.synced_mirror_revision = store.revision;
            store.synced_mirror_signature = Some(signature);
        });
    }

    pub(crate) fn attach_to(&mut self, process_state: &Self) {
        self.0
            .attach_to(&process_state.0, |store| store.states.is_empty());
    }

    pub(crate) fn is_pristine(&self) -> bool {
        self.with_ref(|states| states.is_empty())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|states| states.is_empty())
    }

    pub(crate) fn len(&self) -> usize {
        self.with_ref(|states| states.len())
    }

    /// Read one explicitly registered QuickDraw pixel-state word if present.
    pub(crate) fn get_quickdraw_pixel_state(&self, pixmap_handle: u32) -> Option<u32> {
        self.with_ref(|states| states.get(&pixmap_handle).copied())
    }

    /// Read one process-owned QuickDraw pixel-state word without returning a
    /// reference into the attached adapter's `UnsafeCell`.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 6-32--6-38.
    pub(crate) fn quickdraw_pixel_state(&self, pixmap_handle: u32) -> u32 {
        self.get_quickdraw_pixel_state(pixmap_handle).unwrap_or(0)
    }

    /// Report whether a PixMapHandle has an explicitly registered state word.
    /// A missing entry is distinct from a registered all-zero default while a
    /// native adapter is adopting legacy records during the migration.
    pub(crate) fn has_quickdraw_pixel_state(&self, pixmap_handle: u32) -> bool {
        self.with_ref(|states| states.contains_key(&pixmap_handle))
    }

    /// Register or replace one process-owned QuickDraw pixel-state word.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 6-34--6-38.
    pub(crate) fn set_quickdraw_pixel_state(&self, pixmap_handle: u32, state: u32) {
        self.0.with_mut(|store| {
            if store.states.insert(pixmap_handle, state) != Some(state) {
                store.revision = store.revision.wrapping_add(1);
            }
        });
    }

    /// Drop a disposed PixMapHandle's registered pixel-state word.
    pub(crate) fn remove_quickdraw_pixel_state(&self, pixmap_handle: u32) -> Option<u32> {
        self.0.with_mut(|store| {
            let removed = store.states.remove(&pixmap_handle);
            if removed.is_some() {
                store.revision = store.revision.wrapping_add(1);
            }
            removed
        })
    }

    pub(crate) fn clear(&self) {
        self.0.with_mut(|store| {
            if !store.states.is_empty() {
                store.states.clear();
                store.revision = store.revision.wrapping_add(1);
            }
        });
    }
}

/// Detached-by-default attachment handle for the process-owned QuickDraw graphics port.
///
/// Ordinary clones are snapshots so cloning an adapter cannot couple two
/// processes. Adapters share only through `attach_copy_to` or `activate_copy_to`,
/// under the same serialized runner ownership used for guest RAM and the Memory Manager.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-41--2-42 and 6-29.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedProcessGraphicsPort(SharedProcessValue<u32>);

impl_shared_process_u32_handle!(SharedProcessGraphicsPort);

/// Canonical current graphics device handle for one Macintosh process.
///
/// `GetGDevice`/`SetGDevice` expose one `theGDevice` low-memory global
/// across all CPU architectures in the process, while `GetGWorld`/`SetGWorld`
/// save and restore the graphics device associated with the current port.
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 5-14--5-15 and 6-29.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedProcessGraphicsDevice(SharedProcessValue<u32>);

impl_shared_process_u32_handle!(SharedProcessGraphicsDevice);

/// Canonical desktop scrap for one Macintosh process.
///
/// The Scrap Manager exposes one ordered collection of typed flavors to every
/// execution architecture in the process. TextEdit's private scrap remains a
/// separate adapter detail. Inside Macintosh Volume I (1985), pp. I-453 and
/// I-457--I-459.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProcessScrapState {
    entries: Vec<([u8; 4], Vec<u8>)>,
    count: i16,
    initialized: bool,
    in_memory: bool,
    clipboard_writable: bool,
    handle: Option<u32>,
    handle_dirty: bool,
    stuff_ptr: Option<u32>,
    disk_file: Option<(String, u32)>,
}

/// Copied process Scrap Manager summary returned across an ABI boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessScrapSummary {
    pub(crate) serialized_size: u32,
    pub(crate) count: i16,
    pub(crate) initialized: bool,
    pub(crate) in_memory: bool,
    pub(crate) handle_dirty: bool,
}

/// One copied scrap flavor selected by the process manager.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProcessScrapFlavor {
    pub(crate) data: Vec<u8>,
    pub(crate) serialized_offset: u32,
    pub(crate) payload_offset: u32,
}

impl Default for ProcessScrapState {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            count: 0,
            initialized: false,
            in_memory: true,
            clipboard_writable: true,
            handle: None,
            handle_dirty: false,
            stuff_ptr: None,
            disk_file: None,
        }
    }
}

impl ProcessScrapState {
    fn is_pristine(&self) -> bool {
        self == &Self::default()
    }

    fn append_entry(&mut self, flavor: [u8; 4], data: Vec<u8>) {
        self.entries.push((flavor, data));
        self.handle_dirty = true;
    }

    fn summary(&self) -> ProcessScrapSummary {
        ProcessScrapSummary {
            serialized_size: self
                .entries
                .iter()
                .map(|(_, data)| 8 + ((data.len() as u32 + 1) & !1))
                .sum(),
            count: self.count,
            initialized: self.initialized,
            in_memory: self.in_memory,
            handle_dirty: self.handle_dirty,
        }
    }

    fn serialized_entries(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.summary().serialized_size as usize);
        for (flavor, data) in &self.entries {
            bytes.extend_from_slice(flavor);
            bytes.extend_from_slice(&(data.len() as u32).to_be_bytes());
            bytes.extend_from_slice(data);
            if (data.len() & 1) != 0 {
                bytes.push(0);
            }
        }
        bytes
    }

    fn flavor(&self, requested: [u8; 4]) -> Option<ProcessScrapFlavor> {
        let mut serialized_offset = 0u32;
        let mut payload_offset = 0u32;
        for (flavor, data) in &self.entries {
            if *flavor == requested {
                return Some(ProcessScrapFlavor {
                    data: data.clone(),
                    serialized_offset: serialized_offset.saturating_add(8),
                    payload_offset,
                });
            }
            serialized_offset = serialized_offset
                .saturating_add(8)
                .saturating_add((data.len() as u32 + 1) & !1);
            payload_offset = payload_offset.saturating_add(data.len() as u32);
        }
        None
    }

    fn initialize_and_append_entry(&mut self, flavor: [u8; 4], data: Vec<u8>) {
        self.initialized = true;
        self.append_entry(flavor, data);
    }

    fn zero(&mut self) {
        self.initialized = true;
        self.entries.clear();
        self.count = self.count.wrapping_add(1);
        self.in_memory = true;
        self.handle_dirty = true;
    }

    fn load(&mut self) {
        self.initialized = true;
        if !self.in_memory {
            self.in_memory = true;
            self.handle_dirty = true;
        }
    }

    fn unload(&mut self) -> Result<Option<u32>, ()> {
        if self.in_memory && !self.clipboard_writable {
            return Err(());
        }
        if !self.in_memory {
            return Ok(None);
        }
        self.in_memory = false;
        self.handle_dirty = true;
        Ok(self.handle.take())
    }

    fn ensure_handle(&mut self, allocate: impl FnOnce() -> u32) -> u32 {
        *self.handle.get_or_insert_with(allocate)
    }

    fn mark_handle_clean(&mut self) {
        self.handle_dirty = false;
    }

    fn ensure_stuff_ptr(&mut self, allocate: impl FnOnce() -> u32) -> u32 {
        *self.stuff_ptr.get_or_insert_with(allocate)
    }

    #[cfg(any(test, feature = "test-support"))]
    fn set_clipboard_writable(&mut self, writable: bool) {
        self.clipboard_writable = writable;
    }

    fn replace_entries(&mut self, entries: Vec<([u8; 4], Vec<u8>)>) {
        self.entries = entries;
        self.handle_dirty = true;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessKeyRepeatState {
    key_code: u8,
    char_code: u8,
    next_tick: u32,
}

impl ProcessKeyRepeatState {
    pub(crate) fn key_code(self) -> u8 {
        self.key_code
    }

    pub(crate) fn next_tick(self) -> u32 {
        self.next_tick
    }

    pub(crate) fn message(self) -> u32 {
        ((self.key_code as u32) << 8) | self.char_code as u32
    }
}

/// Process-owned storage for the generated 68K gateway and compatibility
/// stack used by native Mixed Mode callbacks. Both CPU adapters use one
/// logical bridge for a process. Inside Macintosh: PowerPC System Software
/// (1994), pp. 2-12--2-20.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessMixedModeM68kState {
    gateway: u32,
    stack_top: u32,
}

impl ProcessMixedModeM68kState {
    pub(crate) fn is_pristine(&self) -> bool {
        *self == Self::default()
    }
}

/// Canonical mouse and keyboard device state for one Macintosh process.
///
/// Event Manager calls, direct low-memory polling, and either ISA observe the
/// same mouse position, button state, and 128-key map. Inside Macintosh Volume
/// I (1985), pp. I-259--I-263 and I-273--I-275.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessInputState {
    cursor_device_records: Option<crate::cursor_manager::CursorDeviceRecords>,
    mouse_pos: (i16, i16),
    mouse_button: bool,
    key_map: [u8; 16],
    caps_lock_physically_pressed: bool,
    key_repeat: Option<ProcessKeyRepeatState>,
    /// Whether the guest's most recent Toolbox call, from either ISA, was an
    /// event, input, or clock poll. `None` until the first call. Frontends
    /// that present only settled frames read it; it is not device state.
    presentation_settled: Option<bool>,
}

impl ProcessInputState {
    pub(crate) fn is_pristine(&self) -> bool {
        Self {
            presentation_settled: None,
            ..*self
        } == Self::default()
    }

    fn key_is_down(&self, key_code: u8) -> bool {
        if key_code >= 128 {
            return false;
        }
        let byte_index = usize::from(key_code >> 3);
        let mask = 1u8 << (key_code & 0x07);
        (self.key_map[byte_index] & mask) != 0
    }

    fn set_key_down(&mut self, key_code: u8, down: bool) {
        if key_code >= 128 {
            return;
        }
        let byte_index = usize::from(key_code >> 3);
        let mask = 1u8 << (key_code & 0x07);
        if down {
            self.key_map[byte_index] |= mask;
        } else {
            self.key_map[byte_index] &= !mask;
        }
    }
}

/// Canonical QuickDraw cursor state for one Macintosh process.
///
/// InitCursor, SetCursor, HideCursor, and ShowCursor operate on one signed
/// visibility level and one installed image regardless of the executing ISA.
/// Inside Macintosh Volume I (1985), pp. I-167--I-168.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProcessCursorState {
    image: Option<CursorImage>,
    level: i16,
}

impl Default for ProcessCursorState {
    fn default() -> Self {
        Self {
            image: Some(default_arrow_cursor_image()),
            level: 0,
        }
    }
}

impl ProcessCursorState {
    pub(crate) fn is_pristine(&self) -> bool {
        self == &Self::default()
    }

    pub(crate) fn visible(&self) -> bool {
        self.level == 0
    }

    pub(crate) fn init(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn install(&mut self, image: CursorImage) {
        self.image = Some(image);
    }

    pub(crate) fn hide(&mut self) {
        self.level = self.level.saturating_sub(1);
    }

    pub(crate) fn show(&mut self) {
        if self.level < 0 {
            self.level += 1;
        }
    }
}

impl_shared_process_value!(
    SharedProcessCursorState,
    ProcessCursorState,
    attach_to: ProcessCursorState::is_pristine
);

impl SharedProcessCursorState {
    pub(crate) fn snapshot(&self) -> ProcessCursorState {
        self.with_ref(Clone::clone)
    }

    pub(crate) fn visible_image(&self) -> Option<&CursorImage> {
        let state = &*self.0;
        if state.visible() {
            state.image.as_ref()
        } else {
            None
        }
    }

    pub(crate) fn visible(&self) -> bool {
        self.with_ref(ProcessCursorState::visible)
    }

    pub(crate) fn level(&self) -> i16 {
        self.with_ref(|state| state.level)
    }

    pub(crate) fn has_image(&self) -> bool {
        self.with_ref(|state| state.image.is_some())
    }

    pub(crate) fn mono_parts(&self) -> Option<([u8; 32], [u8; 32], i16, i16)> {
        self.with_ref(|state| state.image.as_ref().map(CursorImage::mono_parts))
    }

    pub(crate) fn init(&self) {
        self.with_mut(ProcessCursorState::init);
    }

    pub(crate) fn install(&self, image: CursorImage) {
        self.with_mut(|state| state.install(image));
    }

    pub(crate) fn hide(&self) {
        self.with_mut(ProcessCursorState::hide);
    }

    pub(crate) fn show(&self) {
        self.with_mut(ProcessCursorState::show);
    }

    #[cfg(test)]
    pub(crate) fn set_level_for_test(&self, level: i16) {
        self.with_mut(|state| state.level = level);
    }

    #[cfg(test)]
    pub(crate) fn clear_image_for_test(&self) {
        self.with_mut(|state| state.image = None);
    }
}

impl std::fmt::Debug for SharedProcessCursorState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let snapshot = self.with_ref(Clone::clone);
        formatter
            .debug_tuple("SharedProcessCursorState")
            .field(&snapshot)
            .finish()
    }
}

impl_shared_process_value!(
    SharedProcessMixedModeM68kState,
    ProcessMixedModeM68kState,
    attach_to_copy: ProcessMixedModeM68kState::is_pristine
);

impl SharedProcessMixedModeM68kState {
    pub(crate) fn storage_pair(&self) -> (u32, u32) {
        self.with_ref(|state| (state.gateway, state.stack_top))
    }

    pub(crate) fn snapshot(&self) -> ProcessMixedModeM68kState {
        self.with_ref(|state| *state)
    }

    pub(crate) fn set_storage(&self, gateway: u32, stack_top: u32) {
        self.with_mut(|state| *state = ProcessMixedModeM68kState { gateway, stack_top });
    }

    pub(crate) fn restore_snapshot(&self, snapshot: ProcessMixedModeM68kState) {
        self.with_mut(|state| *state = snapshot);
    }
}

impl std::fmt::Debug for SharedProcessMixedModeM68kState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("SharedProcessMixedModeM68kState")
            .field(&self.snapshot())
            .finish()
    }
}

impl_shared_process_value!(
    SharedProcessInputState,
    ProcessInputState,
    attach_to: ProcessInputState::is_pristine
);

impl SharedProcessInputState {
    pub(crate) fn cursor_device_records(
        &self,
    ) -> Option<crate::cursor_manager::CursorDeviceRecords> {
        self.with_ref(|state| state.cursor_device_records)
    }

    pub(crate) fn set_cursor_device_records(
        &self,
        records: crate::cursor_manager::CursorDeviceRecords,
    ) {
        self.with_mut(|state| state.cursor_device_records = Some(records));
    }

    pub(crate) fn mouse_position(&self) -> (i16, i16) {
        self.with_ref(|state| state.mouse_pos)
    }

    /// Record whether the guest's latest Toolbox call was an event, input,
    /// or clock poll (see `FixtureRunner::should_present_frame`).
    pub(crate) fn note_presentation_settled(&self, settled: bool) {
        self.with_mut(|state| state.presentation_settled = Some(settled));
    }

    pub(crate) fn presentation_settled(&self) -> Option<bool> {
        self.with_ref(|state| state.presentation_settled)
    }

    pub(crate) fn set_mouse_position(&self, position: (i16, i16)) {
        self.with_mut(|state| state.mouse_pos = position);
    }

    pub(crate) fn mouse_button_pressed(&self) -> bool {
        self.with_ref(|state| state.mouse_button)
    }

    pub(crate) fn mouse_state_snapshot(&self) -> ((i16, i16), bool) {
        self.with_ref(|state| (state.mouse_pos, state.mouse_button))
    }

    pub(crate) fn set_mouse_button_pressed(&self, pressed: bool) {
        self.with_mut(|state| state.mouse_button = pressed);
    }

    pub(crate) fn set_mouse_state(&self, position: (i16, i16), pressed: bool) {
        self.with_mut(|state| {
            state.mouse_pos = position;
            state.mouse_button = pressed;
        });
    }

    pub(crate) fn key_map_snapshot(&self) -> [u8; 16] {
        self.with_ref(|state| state.key_map)
    }

    pub(crate) fn key_is_down(&self, key_code: u8) -> bool {
        self.with_ref(|state| state.key_is_down(key_code))
    }

    pub(crate) fn set_key_down(&self, key_code: u8, down: bool) {
        self.with_mut(|state| state.set_key_down(key_code, down));
    }

    pub(crate) fn set_key_map_snapshot(&self, key_map: [u8; 16]) {
        self.with_mut(|state| state.key_map = key_map);
    }

    pub(crate) fn caps_lock_physically_pressed(&self) -> bool {
        self.with_ref(|state| state.caps_lock_physically_pressed)
    }

    pub(crate) fn press_caps_lock(&self) -> bool {
        self.with_mut(|state| {
            if state.caps_lock_physically_pressed {
                false
            } else {
                state.caps_lock_physically_pressed = true;
                true
            }
        })
    }

    pub(crate) fn release_caps_lock(&self) {
        self.with_mut(|state| state.caps_lock_physically_pressed = false);
    }

    pub(crate) fn key_repeat(&self) -> Option<ProcessKeyRepeatState> {
        self.with_ref(|state| state.key_repeat)
    }

    pub(crate) fn has_key_repeat(&self) -> bool {
        self.with_ref(|state| state.key_repeat.is_some())
    }

    pub(crate) fn arm_key_repeat(&self, key_code: u8, char_code: u8, next_tick: u32) {
        self.with_mut(|state| {
            state.key_repeat = Some(ProcessKeyRepeatState {
                key_code,
                char_code,
                next_tick,
            });
        });
    }

    pub(crate) fn advance_key_repeat(&self, next_tick: u32) {
        self.with_mut(|state| {
            if let Some(repeat) = state.key_repeat.as_mut() {
                repeat.next_tick = next_tick;
            }
        });
    }

    pub(crate) fn clear_key_repeat(&self) {
        self.with_mut(|state| state.key_repeat = None);
    }

    pub(crate) fn clear_key_repeat_for(&self, key_code: u8) {
        self.with_mut(|state| {
            if state
                .key_repeat
                .is_some_and(|repeat| repeat.key_code == key_code)
            {
                state.key_repeat = None;
            }
        });
    }
}

impl Default for SharedProcessInputState {
    fn default() -> Self {
        Self(SharedProcessValue::default())
    }
}

impl Clone for SharedProcessInputState {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl std::fmt::Debug for SharedProcessInputState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let snapshot = self.with_ref(|state| *state);
        formatter
            .debug_tuple("SharedProcessInputState")
            .field(&snapshot)
            .finish()
    }
}

#[cfg(test)]
impl SharedProcessInputState {
    pub(crate) fn set_mouse_position_for_test(&self, position: (i16, i16)) {
        self.set_mouse_position(position);
    }

    pub(crate) fn set_mouse_button_for_test(&self, pressed: bool) {
        self.with_mut(|state| state.mouse_button = pressed);
    }

    pub(crate) fn set_key_map_byte_for_test(&self, index: usize, value: u8) {
        self.with_mut(|state| state.key_map[index] = value);
    }

}

impl<T: Default> Default for SharedProcessValue<T> {
    fn default() -> Self {
        Self(Rc::new(UnsafeCell::new(T::default())))
    }
}

impl<T: Clone> Clone for SharedProcessValue<T> {
    fn clone(&self) -> Self {
        Self(Rc::new(UnsafeCell::new((**self).clone())))
    }
}

impl<T: PartialEq> PartialEq for SharedProcessValue<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: PartialEq> PartialEq<T> for SharedProcessValue<T> {
    fn eq(&self, other: &T) -> bool {
        **self == *other
    }
}

impl<T: Eq> Eq for SharedProcessValue<T> {}

impl<T> std::ops::Deref for SharedProcessValue<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: attachment and access are serialized by the owning runner;
        // normal clones allocate detached snapshots.
        unsafe { &*self.0.get() }
    }
}

impl<T> SharedProcessValue<T> {
    pub(crate) fn from_value(value: T) -> Self {
        Self(Rc::new(UnsafeCell::new(value)))
    }

    pub(crate) fn shared_handle(&self) -> Self {
        Self(Rc::clone(&self.0))
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Read this process value for the duration of one serialized operation.
    pub(crate) fn with_ref<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        // SAFETY: the process runner serializes attached adapter access. The
        // closure keeps the shared reference from escaping this operation.
        unsafe { f(&*self.0.get()) }
    }

    /// Mutate this process value for the duration of one serialized operation.
    pub(crate) fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        // SAFETY: the process runner serializes attached adapter access. The
        // closure keeps the mutable reference from escaping this operation.
        unsafe { f(&mut *self.0.get()) }
    }
}

impl_shared_process_value!(
    SharedProcessSoundManager,
    SoundManager,
    attach_to: SoundManager::is_pristine
);

impl SharedProcessSoundManager {
    /// Mutate one process-owned sound channel for the duration of a serialized
    /// operation without allowing the channel borrow to escape.
    pub(crate) fn with_channel_mut<R>(
        &self,
        guest_ptr: u32,
        f: impl FnOnce(&mut SndChannel) -> R,
    ) -> Option<R> {
        self.with_mut(|manager| manager.find_channel_mut(guest_ptr).map(f))
    }

    /// Mutate one process-owned sound channel, creating its canonical state
    /// first when the guest has not registered it explicitly.
    pub(crate) fn with_ensured_channel_mut<R>(
        &self,
        guest_ptr: u32,
        f: impl FnOnce(&mut SndChannel) -> R,
    ) -> R {
        self.with_mut(|manager| f(manager.ensure_channel_mut(guest_ptr)))
    }

    /// Mutate the most recently created channel used by channel-less classic
    /// buffer commands, creating the allocated default channel when needed.
    pub(crate) fn with_default_channel_mut<R>(
        &self,
        f: impl FnOnce(&mut SndChannel) -> R,
    ) -> R {
        self.with_mut(|manager| {
            if manager.channels.is_empty() {
                manager.channels.push(SndChannel::new(0, true));
            }
            f(manager.channels.last_mut().unwrap())
        })
    }

    pub(crate) fn register_channel(
        &self,
        guest_ptr: u32,
        allocated: bool,
        callback_addr: u32,
        callback_architecture: CallbackTaskArchitecture,
    ) {
        self.with_mut(|manager| {
            manager.register_channel(
                guest_ptr,
                allocated,
                callback_addr,
                callback_architecture,
            );
        });
    }

    pub(crate) fn add_channel(&self, channel: SndChannel) {
        self.with_mut(|manager| manager.add_channel(channel));
    }

    pub(crate) fn record_command(&self, command: u16) {
        self.with_mut(|manager| manager.record_command(command));
    }

    pub(crate) fn record_command_code(&self, command: u16) {
        self.with_mut(|manager| manager.record_command_code(command));
    }

    pub(crate) fn note_buffer_command(&self) {
        self.with_mut(SoundManager::note_buffer_command);
    }

    pub(crate) fn note_file_playback(&self) {
        self.with_mut(SoundManager::note_file_playback);
    }

    pub(crate) fn note_unhandled_command(&self, command: u16) {
        self.with_mut(|manager| manager.note_unhandled_command(command));
    }

    pub(crate) fn queue_sound_callback(&self, callback: crate::sound::PendingSoundCallback) {
        self.with_mut(|manager| manager.queue_sound_callback(callback));
    }

    pub(crate) fn queue_doubleback_callback(
        &self,
        callback: crate::sound::PendingDoubleBackCallback,
    ) {
        self.with_mut(|manager| manager.queue_doubleback_callback(callback));
    }

    #[cfg(test)]
    pub(crate) fn replace_pending_process_doublebacks(
        &self,
        doublebacks: Vec<crate::sound::PendingProcessSoundDoubleBack>,
    ) {
        self.with_mut(|manager| manager.pending_process_doublebacks = doublebacks);
    }

    #[cfg(test)]
    pub(crate) fn replace_double_buffer_playbacks(
        &self,
        playbacks: Vec<crate::sound::ProcessSoundDoubleBufferPlayback>,
    ) {
        self.with_mut(|manager| manager.double_buffer_playbacks = playbacks);
    }

    pub(crate) fn play_buffer_command_for_architecture(
        &self,
        guest_ptr: u32,
        samples: Vec<u8>,
        sample_rate_fixed: u32,
        architecture: CallbackTaskArchitecture,
    ) {
        self.with_mut(|manager| {
            manager.play_buffer_command_for_architecture(
                guest_ptr,
                samples,
                sample_rate_fixed,
                architecture,
            );
        });
    }

    pub(crate) fn channel_queue_full(&self, guest_ptr: u32) -> bool {
        self.with_mut(|manager| manager.channel_queue_full(guest_ptr))
    }

    pub(crate) fn enqueue_buffer_command_for_architecture(
        &self,
        guest_ptr: u32,
        samples: Vec<u8>,
        sample_rate_fixed: u32,
        architecture: CallbackTaskArchitecture,
    ) -> bool {
        self.with_mut(|manager| {
            manager.enqueue_buffer_command_for_architecture(
                guest_ptr,
                samples,
                sample_rate_fixed,
                architecture,
            )
        })
    }

    pub(crate) fn play_sys_beep(&self, volume: u32) {
        self.with_mut(|manager| manager.play_sys_beep(volume));
    }

    pub(crate) fn play_file_buffer(
        &self,
        guest_ptr: u32,
        samples: Vec<u8>,
        sample_rate_fixed: u32,
        completion: Option<(CallbackTaskArchitecture, u32)>,
    ) {
        self.with_mut(|manager| {
            manager.play_file_buffer(guest_ptr, samples, sample_rate_fixed, completion);
        });
    }

    pub(crate) fn note_double_buffer_submission(&self) {
        self.with_mut(SoundManager::note_double_buffer_submission);
    }

    pub(crate) fn play_double_buffer_samples(
        &self,
        guest_ptr: u32,
        samples: Vec<StereoSample>,
        sample_rate_fixed: u32,
    ) {
        self.with_mut(|manager| {
            manager.play_double_buffer_samples(guest_ptr, samples, sample_rate_fixed);
        });
    }

    pub(crate) fn enqueue_completion_fence(&self, channel: u32) -> u64 {
        self.with_mut(|manager| manager.enqueue_completion_fence(channel))
    }

    pub(crate) fn create_internal_channel(&self) -> u32 {
        self.with_mut(SoundManager::create_internal_channel)
    }

    pub(crate) fn toggle_file_paused(&self, guest_ptr: u32) -> Option<bool> {
        self.with_mut(|manager| manager.toggle_file_paused(guest_ptr))
    }

    pub(crate) fn quiet_channel(&self, guest_ptr: u32) {
        self.with_mut(|manager| manager.quiet_channel(guest_ptr));
    }

    pub(crate) fn flush_channel(&self, guest_ptr: u32) {
        self.with_mut(|manager| manager.flush_channel(guest_ptr));
    }

    pub(crate) fn stop_double_buffer_playbacks(&self, guest_ptr: u32) {
        self.with_mut(|manager| manager.stop_double_buffer_playbacks(guest_ptr));
    }

    pub(crate) fn execute_immediate_command(&self, guest_ptr: u32, command: SndCommand) {
        self.with_mut(|manager| manager.execute_immediate_command(guest_ptr, command));
    }

    pub(crate) fn enqueue_command(&self, guest_ptr: u32, command: SndCommand) -> bool {
        self.with_mut(|manager| manager.enqueue_command(guest_ptr, command))
    }

    pub(crate) fn set_sys_beep_volume(&self, volume: u32) {
        self.with_mut(|manager| manager.set_sys_beep_volume(volume));
    }

    pub(crate) fn set_default_output_volume(&self, volume: u32) {
        self.with_mut(|manager| manager.set_default_output_volume(volume));
    }

    pub(crate) fn take_channel(&self, guest_ptr: u32) -> Option<SndChannel> {
        self.with_mut(|manager| manager.take_channel(guest_ptr))
    }

    pub(crate) fn remove_channel(&self, guest_ptr: u32) -> bool {
        self.with_mut(|manager| manager.remove_channel(guest_ptr))
    }

    #[cfg(test)]
    pub(crate) fn mix_frame(&self, num_samples: usize) -> Vec<u8> {
        self.with_mut(|manager| manager.mix_frame(num_samples))
    }

    pub(crate) fn mix_frame_stereo(&self, num_samples: usize) -> Vec<u8> {
        self.with_mut(|manager| manager.mix_frame_stereo(num_samples))
    }

    pub(crate) fn dispatch_idle_channel_commands(&self) {
        self.with_mut(SoundManager::dispatch_idle_channel_commands);
    }
}

impl_shared_process_value!(
    SharedProcessCollectionManager,
    ProcessCollectionManagerState,
    attach_to: ProcessCollectionManagerState::is_pristine
);

impl SharedProcessValue<HashSet<u16>> {
    pub(crate) fn insert(&self, refnum: u16) -> bool {
        self.with_mut(|refnums| refnums.insert(refnum))
    }

    pub(crate) fn remove(&self, refnum: &u16) -> bool {
        self.with_mut(|refnums| refnums.remove(refnum))
    }

    pub(crate) fn extend<I>(&self, refnums: I)
    where
        I: IntoIterator<Item = u16>,
    {
        self.with_mut(|current| current.extend(refnums));
    }

    pub(crate) fn take(&self) -> HashSet<u16> {
        self.with_mut(std::mem::take)
    }
}

impl SharedProcessValue<HashSet<String>> {
    pub(crate) fn insert(&self, path: String) -> bool {
        self.with_mut(|paths| paths.insert(path))
    }

    pub(crate) fn remove(&self, path: &str) -> bool {
        self.with_mut(|paths| paths.remove(path))
    }

    pub(crate) fn extend<I>(&self, paths: I)
    where
        I: IntoIterator<Item = String>,
    {
        self.with_mut(|current| current.extend(paths));
    }

    pub(crate) fn take(&self) -> HashSet<String> {
        self.with_mut(std::mem::take)
    }
}

/// The native File Manager can address a newly created file before the end
/// of its execution slice publishes that file to the classic catalog.
pub(crate) struct NativeCatalogMetadata<'a> {
    pub entries: &'a SharedProcessValue<ProcessVfsMetadataMap>,
    pub next_file_id: &'a SharedProcessValue<u32>,
    pub next_timestamp: &'a SharedProcessValue<u32>,
}

impl NativeCatalogMetadata<'_> {
    pub fn set_file_finder_info(
        &self,
        path: &str,
        parent_dir_id: u32,
        file_type: u32,
        creator: u32,
        flags: u16,
        location: [u8; 6],
    ) {
        self.entries.with_mut(|entries| {
            if !entries.contains_key(path) {
                self.next_file_id.with_mut(|id| self.next_timestamp.with_mut(|timestamp| {
                    publish_native_vfs_metadata(
                        entries, id, timestamp, path, parent_dir_id, file_type, creator, flags, false,
                    );
                }));
            }
            if let Some(entry) = entries.get_mut(path) {
                entry.finder_location_and_folder = location;
            }
        });
    }
}

/// All attached File Manager adapters share this revision along with the map.
#[derive(Debug, Clone, Default)]
pub(crate) struct ProcessVfsMetadataMap {
    entries: HashMap<String, ProcessVfsMetadata>,
    revision: u64,
    /// File IDs that PBCreateFileIDRef has made resolvable.
    file_id_references: HashSet<u32>,
}

impl std::ops::Deref for ProcessVfsMetadataMap {
    type Target = HashMap<String, ProcessVfsMetadata>;
    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

impl std::ops::DerefMut for ProcessVfsMetadataMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.revision = self.revision.wrapping_add(1);
        &mut self.entries
    }
}

impl SharedProcessValue<ProcessVfsMetadataMap> {
    pub(crate) fn reserve(&self, additional: usize) {
        self.with_mut(|metadata| metadata.reserve(additional));
    }

    pub(crate) fn insert(
        &self,
        path: String,
        metadata: ProcessVfsMetadata,
    ) -> Option<ProcessVfsMetadata> {
        self.with_mut(|entries| entries.insert(path, metadata))
    }

    pub(crate) fn remove(&self, path: &str) -> Option<ProcessVfsMetadata> {
        self.with_mut(|metadata| metadata.remove(path))
    }

    pub(crate) fn update(
        &self,
        path: &str,
        update: impl FnOnce(&mut ProcessVfsMetadata),
    ) -> bool {
        self.with_mut(|metadata| {
            let Some(entry) = metadata.get_mut(path) else {
                return false;
            };
            update(entry);
            true
        })
    }

    pub(crate) fn has_file_id_reference(&self, file_id: u32) -> bool {
        self.with_ref(|metadata| metadata.file_id_references.contains(&file_id))
    }

    pub(crate) fn add_file_id_reference(&self, file_id: u32) {
        self.with_mut(|metadata| metadata.file_id_references.insert(file_id));
    }

    pub(crate) fn remove_file_id_reference(&self, file_id: u32) {
        self.with_mut(|metadata| metadata.file_id_references.remove(&file_id));
    }

    pub(crate) fn merge_missing(&self, source: HashMap<String, ProcessVfsMetadata>) {
        self.with_mut(|metadata| {
            for (path, entry) in source {
                metadata.entry(path).or_insert(entry);
            }
        });
    }

    pub(crate) fn take(&self) -> HashMap<String, ProcessVfsMetadata> {
        self.with_mut(|metadata| std::mem::take(&mut **metadata))
    }
}

impl SharedProcessValue<ProcessForkMap> {
    pub fn reserve(&self, additional: usize) {
        self.with_mut(|forks| forks.0.reserve(additional));
    }

    pub fn insert(
        &self,
        path: String,
        bytes: impl Into<ProcessForkBytes>,
    ) -> Option<ProcessForkBytes> {
        self.with_mut(|forks| forks.insert(path, bytes))
    }

    pub(crate) fn insert_shared(
        &self,
        path: String,
        bytes: &ProcessForkBytes,
    ) -> Option<ProcessForkBytes> {
        self.with_mut(|forks| forks.insert_shared(path, bytes))
    }

    pub fn remove<Q>(&self, path: &Q) -> Option<ProcessForkBytes>
    where
        String: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.with_mut(|forks| forks.0.remove(path))
    }

    pub fn clear(&self) {
        self.with_mut(|forks| forks.0.clear());
    }

    pub fn retain(&self, keep: impl FnMut(&String, &mut ProcessForkBytes) -> bool) {
        self.with_mut(|forks| forks.0.retain(keep));
    }

    pub(crate) fn take(&self) -> ProcessForkMap {
        self.with_mut(std::mem::take)
    }

    pub(crate) fn ensure_empty(&self, path: String) {
        self.with_mut(|forks| {
            forks.0.entry(path).or_default();
        });
    }

    pub(crate) fn insert_if_absent(
        &self,
        path: String,
        bytes: impl Into<ProcessForkBytes>,
    ) {
        self.with_mut(|forks| {
            forks.0.entry(path).or_insert_with(|| bytes.into());
        });
    }

    pub fn with_entry_mut<Q, R>(
        &self,
        path: &Q,
        update: impl FnOnce(&mut Vec<u8>) -> R,
    ) -> Option<R>
    where
        String: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.with_mut(|forks| forks.with_entry_mut(path, update))
    }

    pub(crate) fn with_entry_or_default_mut<R>(
        &self,
        path: String,
        update: impl FnOnce(&mut Vec<u8>) -> R,
    ) -> R {
        self.with_mut(|forks| forks.0.entry(path).or_default().with_mut(update))
    }
}

impl SharedProcessValue<VecDeque<PendingFileCompletion>> {
    pub(crate) fn push_back(&self, completion: PendingFileCompletion) {
        self.with_mut(|completions| completions.push_back(completion));
    }

    pub(crate) fn pop_front(&self) -> Option<PendingFileCompletion> {
        self.with_mut(VecDeque::pop_front)
    }

    pub(crate) fn extend<I>(&self, completions: I)
    where
        I: IntoIterator<Item = PendingFileCompletion>,
    {
        self.with_mut(|current| current.extend(completions));
    }

    pub(crate) fn take(&self) -> VecDeque<PendingFileCompletion> {
        self.with_mut(std::mem::take)
    }
}

impl SharedProcessValue<Vec<ProcessVfsVolumeRecord>> {
    pub(crate) fn replace(&self, volumes: Vec<ProcessVfsVolumeRecord>) {
        self.with_mut(|current| *current = volumes);
    }

    pub(crate) fn push(&self, volume: ProcessVfsVolumeRecord) {
        self.with_mut(|volumes| volumes.push(volume));
    }

    pub(crate) fn take(&self) -> Vec<ProcessVfsVolumeRecord> {
        self.with_mut(std::mem::take)
    }
}

fn next_vfs_directories_revision() -> u64 {
    static NEXT_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Finder directory fields surrounding frFlags in DInfo, and the complete DXInfo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DirectoryFinderLayout {
    pub bounds: [u8; 8],
    pub location_and_view: [u8; 6],
    pub extended: [u8; 16],
}

/// Process-owned VFS directory list with a monotonic mutation revision.
/// Read-only `Deref` leaves `revision` untouched; `DerefMut` and non-empty
/// construction assign a fresh global revision so `publish_native_vfs_catalogue`
/// detects every mutation, shared-handle edit, `attach_to` transfer, or replacement
/// in O(1) without hashing directory paths on every execution slice.
#[derive(Debug, Default)]
pub(crate) struct ProcessVfsDirectoryRecords {
    entries: Vec<ProcessVfsDirectory>,
    layouts: HashMap<u32, DirectoryFinderLayout>,
    // Creation, modification and backup times, keyed by stable directory ID.
    dates: HashMap<u32, [u32; 3]>,
    revision: u64,
}

impl Clone for ProcessVfsDirectoryRecords {
    fn clone(&self) -> Self {
        Self {
            layouts: self.layouts.clone(),
            dates: self.dates.clone(),
            ..Self::from(self.entries.clone())
        }
    }
}

impl From<Vec<ProcessVfsDirectory>> for ProcessVfsDirectoryRecords {
    fn from(entries: Vec<ProcessVfsDirectory>) -> Self {
        let revision = if entries.is_empty() {
            0
        } else {
            next_vfs_directories_revision()
        };
        Self { entries, revision, layouts: HashMap::new(), dates: HashMap::new() }
    }
}

impl ProcessVfsDirectoryRecords {
    pub(crate) fn dates(&self, id: u32) -> [u32; 3] {
        self.dates.get(&id).copied().unwrap_or_default()
    }

    pub(crate) fn set_dates(&mut self, id: u32, dates: [u32; 3]) {
        self.revision = next_vfs_directories_revision();
        self.dates.insert(id, dates);
    }

    pub(crate) fn finder_layout(&self, id: u32) -> DirectoryFinderLayout {
        self.layouts.get(&id).copied().unwrap_or_default()
    }

    pub(crate) fn set_finder_layout(&mut self, id: u32, layout: DirectoryFinderLayout) {
        if layout == DirectoryFinderLayout::default() {
            self.layouts.remove(&id);
        } else {
            self.layouts.insert(id, layout);
        }
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}

impl std::ops::Deref for ProcessVfsDirectoryRecords {
    type Target = Vec<ProcessVfsDirectory>;

    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

impl std::ops::DerefMut for ProcessVfsDirectoryRecords {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.revision = next_vfs_directories_revision();
        &mut self.entries
    }
}

impl<'a> IntoIterator for &'a ProcessVfsDirectoryRecords {
    type Item = &'a ProcessVfsDirectory;
    type IntoIter = std::slice::Iter<'a, ProcessVfsDirectory>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl SharedProcessValue<ProcessVfsDirectoryRecords> {
    pub(crate) fn replace(&self, directories: Vec<ProcessVfsDirectory>) {
        self.with_mut(|current| *current = directories.into());
    }

    pub(crate) fn push(&self, directory: ProcessVfsDirectory) {
        self.with_mut(|directories| directories.push(directory));
    }

    pub(crate) fn retain(&self, keep: impl FnMut(&ProcessVfsDirectory) -> bool) {
        self.with_mut(|directories| {
            let mut keep = keep;
            directories.revision = next_vfs_directories_revision();
            directories.entries.retain(|directory| {
                let keep = keep(directory);
                if !keep {
                    directories.layouts.remove(&directory.dir_id);
                }
                keep
            });
        });
    }

    fn take(&self) -> ProcessVfsDirectoryRecords {
        self.with_mut(std::mem::take)
    }
}

impl_shared_process_value!(
    SharedProcessDisplayClut,
    [[u16; 3]; 256],
    attach_copy_to: |clut: &[[u16; 3]; 256]| *clut == [[0; 3]; 256] || *clut == standard_mac_8bpp_clut()
);

impl SharedProcessDisplayClut {
    /// Replace one logical or physical display palette as a single serialized
    /// operation. The copied table cannot retain a reference into shared state.
    pub(crate) fn replace(&self, clut: [[u16; 3]; 256]) {
        self.with_mut(|current| *current = clut);
    }

    /// Update one palette entry without exposing a mutable reference beyond
    /// the serialized operation.
    pub(crate) fn set_entry(&self, index: usize, rgb: [u16; 3]) {
        self.with_mut(|clut| clut[index] = rgb);
    }

    /// Fill every entry with one color for deterministic test setup without
    /// exposing the backing array.
    #[cfg(test)]
    pub(crate) fn fill(&self, rgb: [u16; 3]) {
        self.with_mut(|clut| clut.fill(rgb));
    }
}

impl_shared_process_value!(
    SharedProcessScrapState,
    ProcessScrapState,
    attach_to: ProcessScrapState::is_pristine
);

impl SharedProcessScrapState {
    /// Return a copied manager summary without exposing process-owned state.
    pub(crate) fn summary(&self) -> ProcessScrapSummary {
        self.with_ref(ProcessScrapState::summary)
    }

    /// Serialize the ordered scrap flavors in the classic Scrap Manager layout.
    pub(crate) fn serialized_entries(&self) -> Vec<u8> {
        self.with_ref(ProcessScrapState::serialized_entries)
    }

    /// Select the first matching flavor and copy its data and offsets.
    pub(crate) fn flavor(&self, requested: [u8; 4]) -> Option<ProcessScrapFlavor> {
        self.with_ref(|scrap| scrap.flavor(requested))
    }

    pub(crate) fn append_entry(&self, flavor: [u8; 4], data: Vec<u8>) {
        self.with_mut(|scrap| scrap.append_entry(flavor, data));
    }

    pub(crate) fn initialize_and_append_entry(&self, flavor: [u8; 4], data: Vec<u8>) {
        self.with_mut(|scrap| scrap.initialize_and_append_entry(flavor, data));
    }

    pub(crate) fn zero(&self) {
        self.with_mut(ProcessScrapState::zero);
    }

    pub(crate) fn load(&self) {
        self.with_mut(ProcessScrapState::load);
    }

    pub(crate) fn unload(&self) -> Result<Option<u32>, ()> {
        self.with_mut(ProcessScrapState::unload)
    }

    pub(crate) fn ensure_handle(&self, allocate: impl FnOnce() -> u32) -> u32 {
        self.with_mut(|scrap| scrap.ensure_handle(allocate))
    }

    pub(crate) fn mark_handle_clean(&self) {
        self.with_mut(ProcessScrapState::mark_handle_clean);
    }

    pub(crate) fn ensure_stuff_ptr(&self, allocate: impl FnOnce() -> u32) -> u32 {
        self.with_mut(|scrap| scrap.ensure_stuff_ptr(allocate))
    }

    pub(crate) fn disk_file(&self) -> Option<(String, u32)> {
        self.with_ref(|scrap| scrap.disk_file.clone())
    }

    pub(crate) fn set_disk_file(&self, path: String, name_ptr: u32) {
        self.with_mut(|scrap| scrap.disk_file = Some((path, name_ptr)));
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn set_clipboard_writable(&self, writable: bool) {
        self.with_mut(|scrap| scrap.set_clipboard_writable(writable));
    }

    #[cfg(test)]
    pub(crate) fn clipboard_writable_for_test(&self) -> bool {
        self.with_ref(|scrap| scrap.clipboard_writable)
    }

    pub(crate) fn replace_entries(&self, entries: Vec<([u8; 4], Vec<u8>)>) {
        self.with_mut(|scrap| scrap.replace_entries(entries));
    }
}

impl std::fmt::Debug for SharedProcessScrapState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let snapshot = self.with_ref(Clone::clone);
        formatter
            .debug_tuple("SharedProcessScrapState")
            .field(&snapshot)
            .finish()
    }
}

impl fmt::Debug for SharedProcessControlManager {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|manager| {
            formatter
                .debug_tuple("SharedProcessControlManager")
                .field(manager)
                .finish()
        })
    }
}

impl_shared_process_value!(
    SharedProcessControlManager,
    ProcessControlManagerState,
    attach_to: ProcessControlManagerState::is_pristine
);

impl SharedProcessControlManager {
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|manager| manager.is_empty())
    }

    #[cfg(test)]
    pub(crate) fn contains_handle(&self, handle: u32) -> bool {
        self.with_ref(|manager| manager.iter().any(|record| record.handle == handle))
    }

    #[cfg(test)]
    pub(crate) fn records(&self) -> Vec<ProcessControlRecord> {
        self.with_ref(|manager| manager.to_vec())
    }

    pub(crate) fn register(&self, handle: u32, pointer: u32, proc_id: i16, popup_menu_id: i16) {
        self.with_mut(|manager| manager.register(handle, pointer, proc_id, popup_menu_id));
    }

    pub(crate) fn proc_id(&self, pointer: u32) -> i16 {
        self.with_ref(|manager| manager.proc_id(pointer))
    }

    pub(crate) fn note_record_moved(&self, old_pointer: u32, new_pointer: u32) {
        self.with_mut(|manager| manager.note_record_moved(old_pointer, new_pointer));
    }

    pub(crate) fn contains_pointer(&self, pointer: u32) -> bool {
        self.with_ref(|manager| manager.contains_pointer(pointer))
    }

    pub(crate) fn set_font_style(
        &self,
        pointer: u32,
        style: Option<crate::control_manager::ControlFontStyle>,
    ) {
        self.with_mut(|manager| manager.set_font_style(pointer, style));
    }

    pub(crate) fn set_control_data(&self, handle: u32, part: i16, tag: u32, data: Vec<u8>) {
        self.with_mut(|manager| manager.set_control_data(handle, part, tag, data));
    }

    pub(crate) fn get_control_data(&self, handle: u32, part: i16, tag: u32) -> Option<Vec<u8>> {
        self.with_ref(|manager| manager.get_control_data(handle, part, tag).map(<[u8]>::to_vec))
    }

    pub(crate) fn set_proc_id(&self, pointer: u32, proc_id: i16) {
        self.with_mut(|manager| manager.set_proc_id(pointer, proc_id));
    }

    pub(crate) fn associate_handle(&self, handle: u32, pointer: u32) {
        self.with_mut(|manager| manager.associate_handle(handle, pointer));
    }

    pub(crate) fn set_popup_title_width(&self, pointer: u32, width: i16) {
        self.with_mut(|manager| manager.set_popup_title_width(pointer, width));
    }

    pub(crate) fn popup_title_width(&self, pointer: u32, fallback: i16) -> i16 {
        self.with_ref(|manager| manager.popup_title_width(pointer, fallback))
    }

    pub(crate) fn remove_pointer(&self, pointer: u32) {
        self.with_mut(|manager| manager.remove_pointer(pointer));
    }

    #[cfg(test)]
    pub(crate) fn remove_handle(&self, handle: u32) {
        self.with_mut(|manager| manager.remove_handle(handle));
    }
}

impl_shared_process_value!(
    SharedProcessTextEditManager,
    ProcessTextEditManagerState,
    attach_to: ProcessTextEditManagerState::is_pristine
);

impl SharedProcessTextEditManager {
    pub(crate) fn register(&self, handle: u32) {
        self.with_mut(|manager| manager.register(handle));
    }

    pub(crate) fn handles(&self) -> Vec<u32> {
        self.with_ref(ProcessTextEditManagerState::handles)
    }

    pub(crate) fn feature_bit(&self, handle: u32, feature: u16) -> bool {
        self.with_ref(|manager| manager.feature_bit(handle, feature))
    }

    pub(crate) fn set_feature_bit(&self, handle: u32, feature: u16, enabled: bool) {
        self.with_mut(|manager| manager.set_feature_bit(handle, feature, enabled));
    }

    pub(crate) fn remove(&self, handle: &u32) {
        self.with_mut(|manager| manager.remove(handle));
    }

    pub(crate) fn clear_click_tracking(&self) {
        self.with_mut(ProcessTextEditManagerState::clear_click_tracking);
    }

    pub(crate) fn take_click_tracking(&self) -> Option<TextEditClickTracking> {
        self.with_mut(ProcessTextEditManagerState::take_click_tracking)
    }

    pub(crate) fn retain_click_tracking(&self, tracking: TextEditClickTracking) {
        self.with_mut(|manager| manager.retain_click_tracking(tracking));
    }

    pub(crate) fn has_click_tracking(&self) -> bool {
        self.with_ref(ProcessTextEditManagerState::has_click_tracking)
    }

    pub(crate) fn has_classic_click_tracking(&self) -> bool {
        self.with_ref(ProcessTextEditManagerState::has_classic_click_tracking)
    }
}

impl std::fmt::Debug for SharedProcessTextEditManager {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let snapshot = self.with_ref(Clone::clone);
        formatter
            .debug_tuple("SharedProcessTextEditManager")
            .field(&snapshot)
            .finish()
    }
}

impl fmt::Debug for SharedProcessDialogText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|slots| {
            formatter
                .debug_tuple("SharedProcessDialogText")
                .field(slots)
                .finish()
        })
    }
}

impl PartialEq<[Vec<u8>; 4]> for SharedProcessDialogText {
    fn eq(&self, other: &[Vec<u8>; 4]) -> bool {
        self.with_ref(|slots| slots == other)
    }
}

impl PartialEq<&[Vec<u8>; 4]> for SharedProcessDialogText {
    fn eq(&self, other: &&[Vec<u8>; 4]) -> bool {
        self.with_ref(|slots| slots == *other)
    }
}

impl_shared_process_value!(
    SharedProcessDialogText,
    [Vec<u8>; 4],
    attach_to: |slots: &[Vec<u8>; 4]| slots.iter().all(Vec::is_empty)
);

#[allow(dead_code)]
impl SharedProcessDialogText {
    pub(crate) fn slot(&self, index: usize) -> Option<Vec<u8>> {
        self.with_ref(|slots| slots.get(index).cloned())
    }

    /// Replace all four `ParamText` slots within one serialized operation.
    pub(crate) fn set_slots(&self, values: [Vec<u8>; 4]) {
        self.with_mut(|slots| *slots = values);
    }

    /// Replace one `ParamText` slot within a single serialized operation.
    pub(crate) fn set_slot(&self, index: usize, value: Vec<u8>) {
        self.with_mut(|slots| {
            if let Some(slot) = slots.get_mut(index) {
                *slot = value;
            }
        });
    }

    pub(crate) fn snapshot(&self) -> [Vec<u8>; 4] {
        self.with_ref(|slots| slots.clone())
    }

    pub(crate) fn len(&self) -> usize {
        4
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|slots| slots.iter().all(Vec::is_empty))
    }

    pub(crate) fn clear(&self) {
        self.with_mut(|slots| {
            for slot in slots.iter_mut() {
                slot.clear();
            }
        });
    }

    pub(crate) fn iter(&self) -> std::array::IntoIter<Vec<u8>, 4> {
        self.snapshot().into_iter()
    }
}

impl fmt::Debug for SharedProcessEventQueue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|queue| {
            formatter
                .debug_tuple("SharedProcessEventQueue")
                .field(queue)
                .finish()
        })
    }
}

impl PartialEq<EventQueue> for SharedProcessEventQueue {
    fn eq(&self, other: &EventQueue) -> bool {
        self.with_ref(|queue| queue == other)
    }
}

impl PartialEq<std::collections::VecDeque<QueuedEvent>> for SharedProcessEventQueue {
    fn eq(&self, other: &std::collections::VecDeque<QueuedEvent>) -> bool {
        self.with_ref(|queue| **queue == *other)
    }
}

impl PartialEq<&std::collections::VecDeque<QueuedEvent>> for SharedProcessEventQueue {
    fn eq(&self, other: &&std::collections::VecDeque<QueuedEvent>) -> bool {
        self.with_ref(|queue| **queue == **other)
    }
}

impl_shared_process_value!(
    SharedProcessEventQueue,
    EventQueue,
    attach_to: EventQueue::is_pristine
);

#[allow(dead_code)]
impl SharedProcessEventQueue {
    #[inline]
    pub(crate) fn events_version(&self) -> u64 {
        self.0.with_ref(EventQueue::events_version)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|queue| queue.is_empty())
    }

    pub(crate) fn len(&self) -> usize {
        self.with_ref(|queue| queue.len())
    }

    pub(crate) fn front(&self) -> Option<QueuedEvent> {
        self.with_ref(|queue| queue.front().copied())
    }

    pub(crate) fn back(&self) -> Option<QueuedEvent> {
        self.with_ref(|queue| queue.back().copied())
    }

    pub(crate) fn get(&self, index: usize) -> Option<QueuedEvent> {
        self.with_ref(|queue| queue.get(index).copied())
    }

    pub(crate) fn clear(&self) {
        self.with_mut(|queue| queue.clear());
    }

    pub(crate) fn extend<I>(&self, events: I)
    where
        I: IntoIterator<Item = QueuedEvent>,
    {
        self.with_mut(|queue| queue.extend(events));
    }

    pub(crate) fn push_back(&self, event: QueuedEvent) {
        self.with_mut(|queue| queue.push_back(event));
    }

    pub(crate) fn push_front(&self, event: QueuedEvent) {
        self.with_mut(|queue| queue.push_front(event));
    }

    #[allow(dead_code)]
    pub(crate) fn pop_back_event(&self) -> Option<QueuedEvent> {
        self.with_mut(|queue| queue.pop_back())
    }

    pub(crate) fn pop_front(&self) -> Option<QueuedEvent> {
        self.with_mut(|queue| queue.pop_front())
    }

    pub(crate) fn remove(&self, index: usize) -> Option<QueuedEvent> {
        self.with_mut(|queue| queue.remove(index))
    }

    pub(crate) fn retain<F>(&self, predicate: F)
    where
        F: FnMut(&QueuedEvent) -> bool,
    {
        self.with_mut(|queue| queue.retain(predicate));
    }

    pub(crate) fn replace_events(&self, events: std::collections::VecDeque<QueuedEvent>) {
        self.with_mut(|queue| **queue = events);
    }

    pub(crate) fn take(&self) -> EventQueue {
        self.with_mut(std::mem::take)
    }

    pub(crate) fn merge(&self, other: EventQueue) {
        self.with_mut(|queue| queue.merge(other));
    }

    pub(crate) fn invalidate_menu_bar(&self) {
        self.with_mut(EventQueue::invalidate_menu_bar);
    }

    pub(crate) fn take_menu_bar_invalidation(&self) -> bool {
        self.with_mut(EventQueue::take_menu_bar_invalidation)
    }

    pub(crate) fn menu_bar_is_invalid(&self) -> bool {
        self.with_ref(EventQueue::menu_bar_is_invalid)
    }

    pub(crate) fn snapshot(&self) -> EventQueue {
        self.with_ref(|queue| queue.clone())
    }

    pub(crate) fn iter(&self) -> std::vec::IntoIter<QueuedEvent> {
        self.with_ref(|queue| queue.iter().copied().collect::<Vec<_>>())
            .into_iter()
    }
}

impl PartialEq<Option<ProcessMenuTrackingState>> for SharedProcessMenuTracking {
    fn eq(&self, other: &Option<ProcessMenuTrackingState>) -> bool {
        self.with_ref(|state| state == other.as_ref())
    }
}

impl PartialEq<SharedProcessMenuTracking> for Option<ProcessMenuTrackingState> {
    fn eq(&self, other: &SharedProcessMenuTracking) -> bool {
        other == self
    }
}

impl std::ops::Deref for SharedProcessMenuTracking {
    type Target = Option<ProcessMenuTrackingState>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[allow(dead_code)]
impl SharedProcessMenuTracking {
    pub(crate) fn from_inner(inner: crate::guest_call::SharedMenuTracking) -> Self {
        Self(inner)
    }

    pub(crate) fn inner(&self) -> &crate::guest_call::SharedMenuTracking {
        &self.0
    }

    pub(crate) fn inner_mut(&mut self) -> &mut crate::guest_call::SharedMenuTracking {
        &mut self.0
    }

    pub(crate) fn into_inner(self) -> crate::guest_call::SharedMenuTracking {
        self.0
    }

    pub(crate) fn is_view_of(&self, calls: &crate::guest_call::SharedGuestCallStack) -> bool {
        self.0.is_view_of(calls)
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }

    pub(crate) fn is_active(&self) -> bool {
        self.0.context().tracking.is_some()
    }

    pub(crate) fn is_some(&self) -> bool {
        self.is_active()
    }

    pub(crate) fn is_none(&self) -> bool {
        !self.is_active()
    }

    pub(crate) fn is_some_and(&self, f: impl FnOnce(&ProcessMenuTrackingState) -> bool) -> bool {
        self.with_ref(|state| state.is_some_and(f))
    }

    pub(crate) fn as_ref(&self) -> Option<&ProcessMenuTrackingState> {
        self.0.context().tracking.as_ref()
    }

    pub(crate) fn snapshot(&self) -> Option<ProcessMenuTrackingState> {
        self.0.snapshot()
    }

    pub(crate) fn unwrap(&self) -> ProcessMenuTrackingState {
        self.snapshot().unwrap()
    }

    pub(crate) fn expect(&self, msg: &str) -> ProcessMenuTrackingState {
        self.snapshot().expect(msg)
    }

    pub(crate) fn map<R>(&self, f: impl FnOnce(&ProcessMenuTrackingState) -> R) -> Option<R> {
        self.with_ref(|state| state.map(f))
    }

    pub(crate) fn filter(
        &self,
        predicate: impl FnOnce(&ProcessMenuTrackingState) -> bool,
    ) -> Option<ProcessMenuTrackingState> {
        self.snapshot().filter(predicate)
    }

    pub(crate) fn menu_handle(&self) -> Option<u32> {
        self.with_ref(|state| state.map(|s| s.menu_handle))
    }

    pub(crate) fn highlighted_item(&self) -> Option<i16> {
        self.with_ref(|state| state.map(|s| s.highlighted_item))
    }

    pub(crate) fn flash_tick(&self) -> Option<u32> {
        self.with_ref(|state| state.and_then(|s| s.flash_tick))
    }

    pub(crate) fn with_ref<R>(&self, operation: impl FnOnce(Option<&ProcessMenuTrackingState>) -> R) -> R {
        operation(self.0.context().tracking.as_ref())
    }

    pub(crate) fn with_mut<R>(&self, operation: impl FnOnce(&mut Option<ProcessMenuTrackingState>) -> R) -> R {
        self.0.with_context_mut(|context| operation(&mut context.tracking))
    }

    pub(crate) fn with_tracking_mut<R>(
        &self,
        update: impl FnOnce(&mut ProcessMenuTrackingState) -> R,
    ) -> Option<R> {
        self.0.with_tracking_mut(update)
    }

    pub(crate) fn with_context_mut<R>(
        &self,
        update: impl FnOnce(&mut crate::guest_call::MenuTrackingContext) -> R,
    ) -> R {
        self.0.with_context_mut(update)
    }

    pub(crate) fn with_existing_context_mut<R>(
        &self,
        update: impl FnOnce(&mut crate::guest_call::MenuTrackingContext) -> R,
    ) -> Option<R> {
        self.0.with_existing_context_mut(update)
    }

    pub(crate) fn take(&self) -> Option<ProcessMenuTrackingState> {
        self.0.take()
    }

    pub(crate) fn set(&self, tracking: Option<ProcessMenuTrackingState>) {
        self.0.set(tracking);
    }

    pub(crate) fn context(&self) -> &crate::guest_call::MenuTrackingContext {
        self.0.context()
    }

    pub(crate) fn request_menu_hook(&self, mouse_down: bool) -> Option<crate::guest_call::MenuHookKey> {
        self.0.request_menu_hook(mouse_down)
    }

    pub(crate) fn bind_menu_hook(
        &self,
        key: crate::guest_call::MenuHookKey,
        completion: crate::guest_call::MenuHookCompletion,
    ) -> bool {
        self.0.bind_menu_hook(key, completion)
    }

    #[cfg(test)]
    pub(crate) fn enter(&self) -> crate::guest_call::MenuTrackingEntry {
        self.0.enter()
    }

    pub(crate) fn enter_new_call(
        &self,
        call: crate::guest_call::MenuTrackingCall,
    ) -> crate::guest_call::MenuTrackingEntry {
        self.0.enter_new_call(call)
    }

    pub(crate) fn entry_id(&self) -> Option<crate::guest_call::MenuOperationId> {
        self.0.entry_id()
    }

    pub(crate) fn bind_completion(
        &self,
        id: crate::guest_call::MenuOperationId,
        invocation: crate::menu_manager::MenuDefinitionInvocation,
        completion: crate::menu_manager::MenuDefinitionCompletion,
    ) {
        self.0.bind_completion(id, invocation, completion);
    }

    pub(crate) fn ready_call(
        &self,
        isa: crate::guest_procedure::GuestIsa,
    ) -> Option<crate::guest_call::MenuTrackingCall> {
        self.0.ready_call(isa)
    }

    pub(crate) fn resume_call(
        &self,
        isa: crate::guest_procedure::GuestIsa,
    ) -> Option<(crate::guest_call::MenuTrackingCall, crate::guest_call::MenuTrackingEntry)> {
        self.0.resume_call(isa)
    }

    pub(crate) fn begin(&self) -> crate::guest_call::MenuOperationId {
        self.0.begin()
    }

    pub(crate) fn finish_if_idle(&self, id: crate::guest_call::MenuOperationId) {
        self.0.finish_if_idle(id);
    }

    #[cfg(test)]
    pub(crate) fn menu_hook_key(&self) -> Option<crate::guest_call::MenuHookKey> {
        self.0.menu_hook_key()
    }

    #[cfg(test)]
    pub(crate) fn menu_hook_is_pending(&self, key: crate::guest_call::MenuHookKey) -> bool {
        self.0.menu_hook_is_pending(key)
    }
}

impl From<crate::guest_call::SharedMenuTracking> for SharedProcessMenuTracking {
    fn from(inner: crate::guest_call::SharedMenuTracking) -> Self {
        Self(inner)
    }
}

impl From<SharedProcessMenuTracking> for crate::guest_call::SharedMenuTracking {
    fn from(outer: SharedProcessMenuTracking) -> Self {
        outer.0
    }
}

impl fmt::Debug for SharedProcessWindowList {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|windows| {
            formatter
                .debug_tuple("SharedProcessWindowList")
                .field(&windows)
                .finish()
        })
    }
}

impl PartialEq for SharedProcessWindowList {
    fn eq(&self, other: &Self) -> bool {
        self.with_ref(|mine| other.with_ref(|theirs| mine == theirs))
    }
}

impl Eq for SharedProcessWindowList {}

impl PartialEq<Vec<u32>> for SharedProcessWindowList {
    fn eq(&self, other: &Vec<u32>) -> bool {
        self.with_ref(|windows| windows == other.as_slice())
    }
}

impl PartialEq<&[u32]> for SharedProcessWindowList {
    fn eq(&self, other: &&[u32]) -> bool {
        self.with_ref(|windows| windows == *other)
    }
}

impl<const N: usize> PartialEq<[u32; N]> for SharedProcessWindowList {
    fn eq(&self, other: &[u32; N]) -> bool {
        self.with_ref(|windows| windows == other.as_slice())
    }
}

#[allow(dead_code)]
impl SharedProcessWindowList {
    pub(crate) fn from_value(windows: Vec<u32>) -> Self {
        Self(SharedProcessValue::from_value(ProcessWindowListState {
            windows,
            classes: HashMap::new(),
            caller_dialog_private_storage: HashMap::new(),
            dialog_color_tables: HashMap::new(),
            window_color_tables: HashMap::new(),
            proc_ids: HashMap::new(),
            owned_def_procs: HashMap::new(),
        }))
    }

    pub(crate) fn shared_handle(&self) -> Self {
        Self(self.0.shared_handle())
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }

    pub(crate) fn attach_to(&mut self, process_state: &Self) {
        self.0.attach_to(&process_state.0, |state| state.windows.is_empty());
    }

    pub(crate) fn with_ref<R>(&self, operation: impl FnOnce(&[u32]) -> R) -> R {
        self.0.with_ref(|state| operation(state.windows.as_slice()))
    }

    pub(crate) fn with_mut<R>(&self, operation: impl FnOnce(&mut Vec<u32>) -> R) -> R {
        self.0.with_mut(|state| {
            let result = operation(&mut state.windows);
            state.classes.retain(|window, _| state.windows.contains(window));
            state
                .dialog_color_tables
                .retain(|window, _| state.windows.contains(window));
            state
                .window_color_tables
                .retain(|window, _| state.windows.contains(window));
            result
        })
    }

    pub(crate) fn set_caller_dialog_private_storage(&self, dialog: u32, storage: u32) -> Option<u32> {
        self.0
            .with_mut(|state| state.caller_dialog_private_storage.insert(dialog, storage))
    }

    pub(crate) fn take_caller_dialog_private_storage(&self, dialog: u32) -> Option<u32> {
        self.0
            .with_mut(|state| state.caller_dialog_private_storage.remove(&dialog))
    }

    pub(crate) fn has_caller_dialog_private_storage(&self, dialog: u32) -> bool {
        self.0
            .with_ref(|state| state.caller_dialog_private_storage.contains_key(&dialog))
    }

    pub(crate) fn set_dialog_color_table(&self, dialog: u32, color_table: u32) {
        self.0.with_mut(|state| {
            if color_table == 0 {
                state.dialog_color_tables.remove(&dialog);
            } else {
                state.dialog_color_tables.insert(dialog, color_table);
            }
        });
    }

    pub(crate) fn set_window_color_table(&self, window: u32, color_table: u32) {
        self.0.with_mut(|state| {
            if color_table == 0 {
                state.window_color_tables.remove(&window);
            } else {
                state.window_color_tables.insert(window, color_table);
            }
        });
    }

    pub(crate) fn window_color_table(&self, window: u32) -> Option<u32> {
        self.0
            .with_ref(|state| state.window_color_tables.get(&window).copied())
    }

    pub(crate) fn dialog_color_table(&self, dialog: u32) -> Option<u32> {
        self.0
            .with_ref(|state| state.dialog_color_tables.get(&dialog).copied())
    }

    pub(crate) fn dialog_private_address(&self, dialog: u32, offset: u32) -> u32 {
        let public_size = crate::dialog_manager::DIALOG_PUBLIC_RECORD_SIZE;
        debug_assert!(offset >= public_size);
        self.0.with_ref(|state| {
            state
                .caller_dialog_private_storage
                .get(&dialog)
                .map_or_else(
                    || dialog.wrapping_add(offset),
                    |storage| storage.wrapping_add(offset - public_size),
                )
        })
    }

    /// Record the procID a window was created with. Entries are not pruned
    /// with the list, because NewWindow records the procID before it links
    /// the window in; disposal removes them with `forget_window_proc_id`.
    pub(crate) fn set_window_proc_id(&self, window: u32, proc_id: i16) {
        self.0.with_mut(|state| {
            state.proc_ids.insert(window, proc_id);
        });
    }

    pub(crate) fn window_proc_id(&self, window: u32) -> Option<i16> {
        self.0
            .with_ref(|state| state.proc_ids.get(&window).copied())
    }

    pub(crate) fn forget_window_proc_id(&self, window: u32) {
        self.0.with_mut(|state| {
            state.proc_ids.remove(&window);
        });
    }

    /// Record the windowDefProc handle the Window Manager allocated for
    /// `window`.
    pub(crate) fn set_window_owned_def_proc(&self, window: u32, handle: u32) {
        self.0.with_mut(|state| {
            state.owned_def_procs.insert(window, handle);
        });
    }

    /// The windowDefProc handle the Window Manager allocated for `window`,
    /// removing the record.
    pub(crate) fn take_window_owned_def_proc(&self, window: u32) -> Option<u32> {
        self.0.with_mut(|state| state.owned_def_procs.remove(&window))
    }

    pub(crate) fn set_window_class(&self, window: u32, class: u32) {
        self.0.with_mut(|state| {
            if state.windows.contains(&window) {
                state.classes.insert(window, class);
            }
        });
    }

    pub(crate) fn window_class(&self, window: u32) -> Option<u32> {
        self.0.with_ref(|state| state.classes.get(&window).copied())
    }

    pub(crate) fn with_windows<R>(&self, operation: impl FnOnce(&[u32]) -> R) -> R {
        self.with_ref(operation)
    }

    pub(crate) fn with_windows_mut<R>(&self, operation: impl FnOnce(&mut Vec<u32>) -> R) -> R {
        self.with_mut(operation)
    }

    pub(crate) fn windows(&self) -> Vec<u32> {
        self.with_ref(|windows| windows.to_vec())
    }

    pub(crate) fn to_vec(&self) -> Vec<u32> {
        self.windows()
    }

    pub(crate) fn front_window(&self) -> Option<u32> {
        self.with_ref(|windows| windows.first().copied())
    }

    pub(crate) fn first(&self) -> Option<u32> {
        self.front_window()
    }

    pub(crate) fn get(&self, index: usize) -> Option<u32> {
        self.with_ref(|windows| windows.get(index).copied())
    }

    pub(crate) fn contains_window(&self, window: u32) -> bool {
        self.with_ref(|windows| windows.contains(&window))
    }

    pub(crate) fn contains(&self, window: &u32) -> bool {
        self.contains_window(*window)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(|windows| windows.is_empty())
    }

    pub(crate) fn len(&self) -> usize {
        self.with_ref(|windows| windows.len())
    }

    pub(crate) fn push(&self, window: u32) {
        self.with_mut(|windows| windows.push(window));
    }

    pub(crate) fn insert(&self, index: usize, window: u32) {
        self.with_mut(|windows| windows.insert(index, window));
    }

    pub(crate) fn extend<I>(&self, windows: I)
    where
        I: IntoIterator<Item = u32>,
    {
        self.with_mut(|current| current.extend(windows));
    }

    pub(crate) fn clear(&self) {
        self.with_mut(Vec::clear);
    }

    pub(crate) fn replace(&self, windows: Vec<u32>) {
        self.with_mut(|current| *current = windows);
    }

    pub(crate) fn remove(&self, index: usize) -> u32 {
        self.with_mut(|windows| windows.remove(index))
    }

    pub(crate) fn remove_window(&self, window: u32) -> bool {
        self.with_mut(|windows| {
            if let Some(pos) = windows.iter().position(|&w| w == window) {
                windows.remove(pos);
                true
            } else {
                false
            }
        })
    }

    pub(crate) fn retain<F>(&self, predicate: F)
    where
        F: FnMut(&u32) -> bool,
    {
        self.with_mut(|windows| windows.retain(predicate));
    }

    pub(crate) fn pop(&self) -> Option<u32> {
        self.with_mut(Vec::pop)
    }

    pub(crate) fn swap(&self, a: usize, b: usize) {
        self.with_mut(|windows| windows.swap(a, b));
    }

    pub(crate) fn bring_to_front(&self, window: u32) {
        self.with_mut(|windows| {
            windows.retain(|&tracked| tracked != window);
            windows.insert(0, window);
        });
    }

    pub(crate) fn send_behind(&self, window: u32, behind: u32) {
        self.with_mut(|windows| {
            windows.retain(|&w| w != window);
            if behind == 0 {
                windows.push(window);
            } else if let Some(idx) = windows.iter().position(|&w| w == behind) {
                windows.insert(idx + 1, window);
            } else {
                windows.push(window);
            }
        });
    }

    pub(crate) fn reorder(&self, window: u32, behind: u32, front: bool) {
        self.with_mut(|windows| {
            windows.retain(|candidate| *candidate != window);
            if front || behind == u32::MAX {
                windows.insert(0, window);
            } else if behind == 0 {
                windows.push(window);
            } else if let Some(index) = windows.iter().position(|candidate| *candidate == behind) {
                windows.insert(index + 1, window);
            } else {
                windows.push(window);
            }
        });
    }
}

impl fmt::Debug for SharedProcessListManager {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|manager| {
            formatter
                .debug_tuple("SharedProcessListManager")
                .field(manager)
                .finish()
        })
    }
}

impl_shared_process_value!(
    SharedProcessListManager,
    ProcessListManagerState,
    attach_to: ProcessListManagerState::is_pristine
);

impl SharedProcessListManager {
    pub(crate) fn insert_record(
        &self,
        handle: u32,
        record: crate::list_manager::ProcessListRecord,
    ) {
        self.with_mut(|manager| manager.insert_record(handle, record));
    }

    pub(crate) fn remove_record(
        &self,
        handle: u32,
    ) -> Option<crate::list_manager::ProcessListRecord> {
        self.with_mut(|manager| manager.remove_record(handle))
    }

    pub(crate) fn with_record_mut<R>(
        &self,
        handle: u32,
        f: impl FnOnce(&mut crate::list_manager::ProcessListRecord) -> R,
    ) -> Option<R> {
        self.with_mut(|manager| manager.with_record_mut(handle, f))
    }

    pub(crate) fn with_record_ref<R>(
        &self,
        handle: u32,
        f: impl FnOnce(&crate::list_manager::ProcessListRecord) -> R,
    ) -> Option<R> {
        self.with_ref(|manager| manager.with_record_ref(handle, f))
    }

    pub(crate) fn get_record(
        &self,
        handle: u32,
    ) -> Option<crate::list_manager::ProcessListRecord> {
        self.with_ref(|manager| manager.get_record(handle))
    }

    pub(crate) fn records(&self) -> Vec<crate::list_manager::ProcessListRecord> {
        self.with_ref(ProcessListManagerState::records)
    }

    #[cfg(test)]
    pub(crate) fn contains_handle(&self, handle: u32) -> bool {
        self.with_ref(|manager| manager.contains_handle(handle))
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.with_ref(ProcessListManagerState::len)
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn is_empty(&self) -> bool {
        self.with_ref(ProcessListManagerState::is_empty)
    }

    #[allow(dead_code)]
    pub(crate) fn clear(&self) {
        self.with_mut(ProcessListManagerState::clear);
    }
}

impl_shared_process_task_vec!(SharedProcessTimerTasks, ProcessTimerTask);

#[allow(dead_code)]
impl SharedProcessTimerTasks {
    pub(crate) fn attach_timer_tasks_to(&mut self, target: &Self) {
        self.attach_to(target);
    }
}

impl_shared_process_task_vec!(SharedProcessVblTasks, ProcessVblTask);

#[allow(dead_code)]
impl SharedProcessVblTasks {
    pub(crate) fn attach_vbl_tasks_to(&mut self, target: &Self) {
        self.attach_to(target);
    }
}

impl_shared_process_value!(
    SharedProcessAppleEventDescriptors,
    ProcessAppleEventDescriptors,
    attach_to: ProcessAppleEventDescriptors::is_pristine
);

#[allow(dead_code)]
impl SharedProcessAppleEventDescriptors {
    pub(crate) fn attach_apple_event_descriptors_to(&mut self, target: &Self) {
        self.attach_to(target);
    }

    pub(crate) fn snapshot(&self) -> ProcessAppleEventDescriptors {
        self.with_ref(|state| state.clone())
    }
}

impl fmt::Debug for SharedProcessDisplayGamma {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|gamma| {
            formatter
                .debug_struct("SharedProcessDisplayGamma")
                .field("explicit", &gamma.explicit)
                .finish_non_exhaustive()
        })
    }
}

impl_shared_process_value!(
    SharedProcessDisplayGamma,
    ProcessDisplayGammaState,
    attach_to: ProcessDisplayGammaState::is_pristine
);

#[allow(dead_code)]
impl SharedProcessDisplayGamma {
    /// Copy the current transfer table without lending a reference into the
    /// process-owned storage across an ABI or callback boundary.
    pub(crate) fn table(&self) -> DisplayGamma {
        self.with_ref(|state| state.table)
    }

    pub(crate) fn is_explicit(&self) -> bool {
        self.with_ref(|state| state.explicit)
    }

    /// Publish a guest-installed table and its provenance atomically.
    pub(crate) fn install(&self, table: DisplayGamma) {
        self.with_mut(|state| {
            state.table = table;
            state.explicit = true;
        });
    }

    /// Restore a compatibility default only while no guest table is active.
    pub(crate) fn set_implicit(&self, table: DisplayGamma) {
        self.with_mut(|state| {
            if !state.explicit {
                state.table = table;
            }
        });
    }

    pub(crate) fn snapshot(&self) -> ProcessDisplayGammaState {
        self.with_ref(|state| *state)
    }
}

impl fmt::Debug for SharedProcessCallbackScheduling {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with_ref(|scheduling| {
            formatter
                .debug_struct("SharedProcessCallbackScheduling")
                .field("current_subtick", &scheduling.current_subtick)
                .field("system_vbl_queue_anchor", &scheduling.system_vbl_queue_anchor)
                .field("primary_vbl_slot", &scheduling.primary_vbl_slot)
                .field("extended_wakeups_count", &scheduling.extended_wakeups.len())
                .finish_non_exhaustive()
        })
    }
}

impl_shared_process_value!(
    SharedProcessCallbackScheduling,
    ProcessCallbackScheduling,
    attach_to: ProcessCallbackScheduling::is_pristine
);

#[allow(dead_code)]
impl SharedProcessCallbackScheduling {
    pub(crate) fn snapshot(&self) -> ProcessCallbackScheduling {
        self.with_ref(Clone::clone)
    }

    pub(crate) fn current_subtick(&self) -> u64 {
        self.with_ref(ProcessCallbackScheduling::current_subtick)
    }

    pub(crate) fn set_current_subtick(&self, subtick: u64) {
        self.with_mut(|scheduling| scheduling.set_current_subtick(subtick));
    }

    pub(crate) fn advance_current_subtick_min(&self, min_subtick: u64) -> u64 {
        self.with_mut(|scheduling| scheduling.advance_current_subtick_min(min_subtick))
    }

    pub(crate) fn extended_wakeup(&self, task_ptr: u32) -> Option<u64> {
        self.with_ref(|scheduling| scheduling.extended_wakeup(task_ptr))
    }

    pub(crate) fn set_extended_wakeup(&self, task_ptr: u32, wakeup: u64) {
        self.with_mut(|scheduling| scheduling.set_extended_wakeup(task_ptr, wakeup));
    }

    pub(crate) fn remove_extended_wakeup(&self, task_ptr: u32) -> Option<u64> {
        self.with_mut(|scheduling| scheduling.remove_extended_wakeup(task_ptr))
    }

    pub(crate) fn system_vbl_queue_anchor(&self) -> u32 {
        self.with_ref(ProcessCallbackScheduling::system_vbl_queue_anchor)
    }

    pub(crate) fn set_system_vbl_queue_anchor(&self, anchor: u32) {
        self.with_mut(|scheduling| scheduling.set_system_vbl_queue_anchor(anchor));
    }

    pub(crate) fn primary_vbl_slot(&self) -> i16 {
        self.with_ref(ProcessCallbackScheduling::primary_vbl_slot)
    }

    pub(crate) fn set_primary_vbl_slot(&self, slot: i16) {
        self.with_mut(|scheduling| scheduling.set_primary_vbl_slot(slot));
    }

    pub(crate) fn reset(&self) {
        self.with_mut(|scheduling| *scheduling = ProcessCallbackScheduling::default());
    }
}

impl PartialEq<ProcessCallbackScheduling> for SharedProcessCallbackScheduling {
    fn eq(&self, other: &ProcessCallbackScheduling) -> bool {
        self.with_ref(|current| current == other)
    }
}

impl PartialEq<&ProcessCallbackScheduling> for SharedProcessCallbackScheduling {
    fn eq(&self, other: &&ProcessCallbackScheduling) -> bool {
        self.with_ref(|current| current == *other)
    }
}

impl_shared_process_value!(
    SharedProcessResourcePolicy,
    ProcessResourcePolicyState,
    attach_to_copy: ProcessResourcePolicyState::is_pristine
);

impl SharedProcessResourcePolicy {
    #[allow(dead_code)]
    pub(crate) fn snapshot(&self) -> ProcessResourcePolicyState {
        self.with_ref(|policy| *policy)
    }

    #[allow(dead_code)]
    pub(crate) fn reset(&self) {
        self.with_mut(|policy| *policy = ProcessResourcePolicyState::default());
    }

    /// Return whether Resource Manager lookups automatically load data.
    pub(crate) fn res_load(&self) -> bool {
        self.with_ref(ProcessResourcePolicyState::res_load)
    }

    /// Return whether released Resource Manager handles become purgeable.
    pub(crate) fn res_purge(&self) -> bool {
        self.with_ref(ProcessResourcePolicyState::res_purge)
    }

    /// Scope a `SetResLoad` policy update to one serialized operation.
    pub(crate) fn set_res_load(&self, enabled: bool) {
        self.with_mut(|policy| policy.set_res_load(enabled));
    }

    /// Scope a `SetResPurge` policy update to one serialized operation.
    pub(crate) fn set_res_purge(&self, enabled: bool) {
        self.with_mut(|policy| policy.set_res_purge(enabled));
    }
}

impl_shared_process_value!(
    SharedProcessAppleEventLaunchState,
    ProcessAppleEventLaunchState,
    attach_to_copy: ProcessAppleEventLaunchState::is_pristine
);

impl SharedProcessAppleEventLaunchState {
    /// Read the launch capability without returning a reference into the
    /// process-owned `UnsafeCell`. A callback may enter the other ISA gateway
    /// after this operation returns, so no borrow can cross that boundary.
    pub(crate) fn is_high_level_event_aware(&self) -> bool {
        self.with_ref(|state| state.high_level_event_aware)
    }

    /// Update the process launch capability while keeping the mutable access
    /// scoped to this operation.
    pub(crate) fn set_high_level_event_aware(&self, aware: bool) {
        self.with_mut(|state| state.high_level_event_aware = aware);
    }

    /// Return whether the process-wide synthetic `kAEOpenApplication` has
    /// already been claimed by either attached Event Manager gateway.
    #[cfg(test)]
    pub(crate) fn is_open_application_event_sent(&self) -> bool {
        self.with_ref(|state| state.open_application_event_sent)
    }

    /// Set the process-wide one-shot state for a test fixture.
    pub(crate) fn set_open_application_event_sent(&self, sent: bool) {
        self.with_mut(|state| state.open_application_event_sent = sent);
    }

    /// Start a new application launch with the capability parsed from its
    /// `SIZE` resource and no previously delivered synthetic event.
    pub(crate) fn reset_for_launch(&self, high_level_event_aware: bool) {
        self.with_mut(|state| {
            state.high_level_event_aware = high_level_event_aware;
            state.open_application_event_sent = false;
            state.open_application_event_delivered = false;
            state.outstanding_open_application_event = false;
        });
    }

    /// Delivery exposes the launch high-level event to AcceptHighLevelEvent.
    /// Its data is empty, but it is still an outstanding event until accepted.
    pub(crate) fn note_open_application_event_delivered(&self) {
        self.with_mut(|state| {
            state.open_application_event_delivered = true;
            state.outstanding_open_application_event = true;
        });
    }

    pub(crate) fn is_open_application_event_delivered(&self) -> bool {
        self.with_ref(|state| state.open_application_event_delivered)
    }

    pub(crate) fn accept_open_application_event(&self) -> bool {
        self.with_mut(|state| std::mem::take(&mut state.outstanding_open_application_event))
    }

    /// Read whether an event poll would synthesize the launch event, without
    /// claiming it or changing the event queue.
    pub(crate) fn has_unclaimed_open_application_event(&self) -> bool {
        self.with_ref(|state| state.high_level_event_aware && !state.open_application_event_sent)
    }

    /// Atomically claim the process-wide one-shot launch event. The caller
    /// must still check its event mask before invoking this method.
    pub(crate) fn claim_open_application_event(&self) -> bool {
        self.with_mut(|state| {
            if !state.high_level_event_aware || state.open_application_event_sent {
                return false;
            }
            state.open_application_event_sent = true;
            true
        })
    }
}

impl std::fmt::Debug for SharedProcessAppleEventLaunchState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let snapshot = self.with_ref(|state| *state);
        formatter
            .debug_tuple("SharedProcessAppleEventLaunchState")
            .field(&snapshot)
            .finish()
    }
}


impl<T: Default> SharedProcessValue<T> {
    pub(crate) fn attach_to(&mut self, process_value: &Self, is_empty: impl Fn(&T) -> bool) {
        if Rc::ptr_eq(&self.0, &process_value.0) {
            return;
        }
        assert!(
            is_empty(self) || is_empty(process_value),
            "cannot attach two populated process manager collections"
        );
        if is_empty(process_value) {
            // SAFETY: attachment occurs before the adapter is exposed through
            // the runner, so no references into either value exist.
            unsafe {
                *process_value.0.get() = self.with_mut(std::mem::take);
            }
        }
        self.0 = Rc::clone(&process_value.0);
    }
}

impl<T: Copy + PartialEq> SharedProcessValue<T> {
    fn attach_copy_to(&mut self, process_value: &Self, is_pristine: impl Fn(&T) -> bool) {
        if Rc::ptr_eq(&self.0, &process_value.0) {
            return;
        }
        assert!(
            is_pristine(self) || is_pristine(process_value) || **self == **process_value,
            "cannot attach two populated process manager values"
        );
        if is_pristine(process_value) && !is_pristine(self) {
            // SAFETY: attachment occurs before either adapter is exposed.
            unsafe {
                *process_value.0.get() = **self;
            }
        }
        self.0 = Rc::clone(&process_value.0);
    }

    fn activate_copy_to(&mut self, process_value: &Self) {
        if Rc::ptr_eq(&self.0, &process_value.0) {
            return;
        }
        // SAFETY: application activation occurs while the runner exclusively
        // owns both adapters and before guest execution resumes.
        unsafe {
            *process_value.0.get() = **self;
        }
        self.0 = Rc::clone(&process_value.0);
    }
}

impl Default for SharedProcessFileSystem {
    fn default() -> Self {
        Self(Rc::new(UnsafeCell::new(ProcessFileSystemState::default())))
    }
}

impl Clone for SharedProcessFileSystem {
    fn clone(&self) -> Self {
        Self(Rc::new(UnsafeCell::new((**self).clone())))
    }
}

impl std::ops::Deref for SharedProcessFileSystem {
    type Target = ProcessFileSystemState;

    fn deref(&self) -> &Self::Target {
        // SAFETY: attached CPU adapters are private children of one runner,
        // and every execution entry point requires an exclusive mutable
        // runner borrow. Detached clones receive an independent allocation.
        unsafe { &*self.0.get() }
    }
}

impl SharedProcessFileSystem {
    /// Mutate this process file system for the duration of one operation.
    ///
    /// The runner serializes attached adapter execution, while the exclusive
    /// handle borrow prevents one adapter from opening overlapping mutable
    /// views through the same handle.
    pub(crate) fn with_mut<R>(
        &mut self,
        operation: impl FnOnce(&mut ProcessFileSystemState) -> R,
    ) -> R {
        // SAFETY: attached CPU adapters are private children of one runner,
        // and execution is serialized through an exclusive runner borrow.
        // The returned type cannot borrow from this scoped mutable view.
        operation(unsafe { &mut *self.0.get() })
    }

    /// Return another handle to this process file system without detaching
    /// its records. Execution adapters use this when a long-running call
    /// needs scoped mutable access to process-owned state while retaining
    /// access to their own adapter fields.
    pub(crate) fn shared_handle(&self) -> Self {
        Self(Rc::clone(&self.0))
    }

    pub(crate) fn from_state(state: ProcessFileSystemState) -> Self {
        Self(Rc::new(UnsafeCell::new(state)))
    }

    pub(crate) fn detached_vfs_snapshot(&self) -> Self {
        Self::from_state((**self).detached_vfs_snapshot())
    }

    pub(crate) fn attach_to(&mut self, process_file_system: &Self) {
        if Rc::ptr_eq(&self.0, &process_file_system.0) {
            return;
        }
        // SAFETY: adapters attach before being exposed through the runner.
        // The process allocation must remain stable because the classic
        // dispatcher may already share its nested catalogue and fork handles.
        unsafe {
            (&mut *process_file_system.0.get()).merge_from(&mut *self.0.get());
        }
        self.0 = Rc::clone(&process_file_system.0);
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessHandleRecord {
    pub handle: u32,
    pub ptr: u32,
    pub size: u32,
    pub capacity: u32,
}

/// Heap selected by a Memory Manager handle request.
///
/// Classic trap words carry this distinction in their OS-routine bits. The
/// native InterfaceLib entry points used by this runtime currently expose the
/// process's current heap only. The allocator backends may still retain their
/// own physical layout: the request records the Macintosh policy while the
/// selected backend chooses addresses and alignment. Inside Macintosh:
/// Memory (1992), pp. 2-29--2-32 and 2-80--2-84.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessHandleHeap {
    Current,
    System,
}

/// Architecture-neutral request for an ordinary `NewHandle` operation.
///
/// ABI adapters decode their signed Macintosh `Size` into this value and
/// encode the returned [`ProcessNewHandleResult`]. `TempNewHandle` is
/// intentionally not represented here: its result-code pointer and temporary
/// lifetime are a separate operation. Inside Macintosh: Memory (1992),
/// pp. 2-29--2-32 and 2-67--2-68.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessNewHandleRequest {
    pub(crate) logical_size: i32,
    pub(crate) clear: bool,
    pub(crate) heap: ProcessHandleHeap,
}

impl ProcessNewHandleRequest {
    pub(crate) const fn new(logical_size: i32, clear: bool, heap: ProcessHandleHeap) -> Self {
        Self {
            logical_size,
            clear,
            heap,
        }
    }

    pub(crate) fn from_unsigned(
        logical_size: u32,
        clear: bool,
        heap: ProcessHandleHeap,
    ) -> Option<Self> {
        Some(Self::new(i32::try_from(logical_size).ok()?, clear, heap))
    }
}

/// Architecture-neutral completion of an ordinary `NewHandle` operation.
///
/// `handle` and `data_ptr` are guest addresses selected by the backend and are
/// deliberately not compared across ISAs. The error and initial handle state
/// are the semantic result shared by both ABI adapters. Inside Macintosh:
/// Memory (1992), pp. 2-29--2-32 and 2-46--2-49.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessNewHandleResult {
    pub(crate) handle: u32,
    pub(crate) data_ptr: u32,
    pub(crate) error: i16,
    pub(crate) state_bits: u8,
}

impl ProcessNewHandleResult {
    // NewHandle returns an unlocked, unpurgeable, non-resource block. The
    // resource and purgeable bits are clear in the Memory Manager's state
    // byte until the caller explicitly changes them. Inside Macintosh:
    // Memory (1992), pp. 2-27 and 2-46--2-49.
    const INITIAL_STATE_BITS: u8 = 0;

    fn success(handle: u32, data_ptr: u32) -> Self {
        Self {
            handle,
            data_ptr,
            error: 0,
            state_bits: Self::INITIAL_STATE_BITS,
        }
    }

    fn failure(error: i16) -> Self {
        Self {
            handle: 0,
            data_ptr: 0,
            error,
            state_bits: 0,
        }
    }

    pub(crate) fn succeeded(self) -> bool {
        self.error == 0 && self.handle != 0 && self.data_ptr != 0
    }
}

/// Physical guest-memory backend for one process-level `NewHandle` request.
///
/// This is an ABI-neutral service boundary, not an allocator abstraction:
/// classic allocations remain 4-byte aligned in `MacMemoryBus`, while native
/// allocations retain their 16-byte alignment and native free lists.
pub(crate) enum ProcessNewHandleBackend<'a> {
    Classic(&'a mut MacMemoryBus),
    Native(&'a mut GuestAddressSpace),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessPtrRecord {
    pub ptr: u32,
    pub size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessHandleStateRecord {
    pub handle: u32,
    pub locked: bool,
    pub high_locked: bool,
    pub no_purge: bool,
    pub resource: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ProcessAppleEventHandler {
    pub(crate) procedure: GuestProcedure,
    pub(crate) refcon: u32,
}

/// One process's application and system AppleEvent dispatch tables.
///
/// Get and remove use the exact key supplied by the caller, while dispatch
/// searches the application table before the system table and considers the
/// exact, class-wildcard, ID-wildcard, and double-wildcard keys in that order.
/// Inside Macintosh: Interapplication Communication (1993), pp. 4-62--4-68.
#[derive(Debug, Default)]
pub(crate) struct SharedProcessAppleEventHandlers(
    Rc<RefCell<HashMap<(bool, u32, u32), ProcessAppleEventHandler>>>,
);

impl Clone for SharedProcessAppleEventHandlers {
    fn clone(&self) -> Self {
        Self(Rc::new(RefCell::new(self.0.borrow().clone())))
    }
}

impl PartialEq for SharedProcessAppleEventHandlers {
    fn eq(&self, other: &Self) -> bool {
        *self.0.borrow() == *other.0.borrow()
    }
}

impl Eq for SharedProcessAppleEventHandlers {}

impl SharedProcessAppleEventHandlers {
    pub(crate) fn attach_to(&mut self, process_handlers: &Self) {
        if Rc::ptr_eq(&self.0, &process_handlers.0) {
            return;
        }
        assert!(
            self.0.borrow().is_empty() || process_handlers.0.borrow().is_empty(),
            "cannot attach two populated AppleEvent dispatch tables"
        );
        let handlers = std::mem::take(&mut *self.0.borrow_mut());
        self.0 = Rc::clone(&process_handlers.0);
        self.0.borrow_mut().extend(handlers);
    }

    pub(crate) fn install(
        &self,
        is_system_handler: bool,
        event_class: u32,
        event_id: u32,
        handler: ProcessAppleEventHandler,
    ) {
        self.0
            .borrow_mut()
            .insert((is_system_handler, event_class, event_id), handler);
    }

    pub(crate) fn get(
        &self,
        is_system_handler: bool,
        event_class: u32,
        event_id: u32,
    ) -> Option<ProcessAppleEventHandler> {
        self.0
            .borrow()
            .get(&(is_system_handler, event_class, event_id))
            .copied()
    }

    pub(crate) fn remove(
        &self,
        is_system_handler: bool,
        event_class: u32,
        event_id: u32,
        procedure: u32,
    ) -> bool {
        let key = (is_system_handler, event_class, event_id);
        let mut handlers = self.0.borrow_mut();
        let matches = handlers.get(&key).is_some_and(|handler| {
            procedure == 0 || handler.procedure.original_pointer == procedure
        });
        if matches {
            handlers.remove(&key);
        }
        matches
    }

    pub(crate) fn handler_for(
        &self,
        event_class: u32,
        event_id: u32,
        wildcard: u32,
    ) -> Option<ProcessAppleEventHandler> {
        let handlers = self.0.borrow();
        for is_system_handler in [false, true] {
            for key in [
                (is_system_handler, event_class, event_id),
                (is_system_handler, event_class, wildcard),
                (is_system_handler, wildcard, event_id),
                (is_system_handler, wildcard, wildcard),
            ] {
                if let Some(handler) = handlers.get(&key) {
                    return Some(*handler);
                }
            }
        }
        None
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.0.borrow().len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessNativeHeapState {
    pub(crate) heap_base: u32,
    pub(crate) heap_cursor: u32,
    pub(crate) heap_limit: u32,
    pub(crate) last_mem_error: i16,
    pub(crate) heap_maximized: bool,
    pub(crate) master_pointer_blocks_requested: u32,
}

/// Drop the notes about fragments in a block that is released or moved.
fn forget_unprepared_fragments(records: &mut BTreeSet<u32>, start: u32, size: u32) {
    records.retain(|&record| record < start || record - start >= size);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessNativeAllocatorState {
    initial_heap: ProcessNativeHeapState,
    pub(crate) heap: ProcessNativeHeapState,
    pub(crate) ptrs: Vec<ProcessPtrRecord>,
    pub(crate) free_ptr_blocks: Vec<ProcessPtrRecord>,
    pub(crate) free_handle_blocks: Vec<ProcessHandleRecord>,
    /// See `ProcessNativeMemoryManager::note_unprepared_fragment`.
    unprepared_fragments: BTreeSet<u32>,
}

impl ProcessNativeAllocatorState {
    /// Return a pointer block to the free list, merging it with adjacent free
    /// blocks so a heap churned by blocks of varying sizes (offscreen GWorlds,
    /// decoded images) can satisfy a later large request without growing.
    fn release_ptr_block(&mut self, ptr: u32, size: u32) {
        forget_unprepared_fragments(&mut self.unprepared_fragments, ptr, size);
        let block_end = |ptr: u32, size: u32| {
            ProcessNativeMemoryManager::native_allocation_size(size)
                .and_then(|capacity| ptr.checked_add(capacity))
        };
        let Some(mut end) = block_end(ptr, size) else {
            self.free_ptr_blocks.push(ProcessPtrRecord { ptr, size });
            return;
        };
        let mut start = ptr;
        let mut merged = false;
        while let Some(index) = self.free_ptr_blocks.iter().position(|free| {
            free.ptr == end || block_end(free.ptr, free.size) == Some(start)
        }) {
            let free = self.free_ptr_blocks.swap_remove(index);
            start = start.min(free.ptr);
            end = end.max(block_end(free.ptr, free.size).unwrap_or(end));
            merged = true;
        }
        // Free space at the top of the heap rejoins the unallocated tail, so
        // a later large request can span it and the space above the cursor.
        if end == self.heap.heap_cursor && start >= self.heap.heap_base {
            self.heap.heap_cursor = start;
            return;
        }
        self.free_ptr_blocks.push(if merged {
            ProcessPtrRecord {
                ptr: start,
                size: end - start,
            }
        } else {
            ProcessPtrRecord { ptr, size }
        });
    }

    /// Remove free block `index` for an allocation of `required` aligned
    /// bytes, returning its unused tail to the free list.
    fn take_ptr_block(&mut self, index: usize, required: u32) {
        let free = self.free_ptr_blocks.swap_remove(index);
        if let Some(capacity) = ProcessNativeMemoryManager::native_allocation_size(free.size) {
            if capacity > required {
                self.free_ptr_blocks.push(ProcessPtrRecord {
                    ptr: free.ptr + required,
                    size: capacity - required,
                });
            }
        }
    }
}

/// Shared process metadata indexed by a guest address.
///
/// CPU adapters retain clones of this handle, not copies of its map, so
/// Memory Manager mutations are visible before an execution slice returns.
#[derive(Debug, Clone)]
pub(crate) struct SharedProcessMap<V>(Rc<RefCell<HashMap<u32, V>>>);

impl<V> Default for SharedProcessMap<V> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(HashMap::new())))
    }
}

impl<V: Copy> SharedProcessMap<V> {
    pub(crate) fn detached_clone(&self) -> Self {
        Self(Rc::new(RefCell::new(self.0.borrow().clone())))
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn insert(&self, key: u32, value: V) -> Option<V> {
        self.0.borrow_mut().insert(key, value)
    }

    pub(crate) fn remove(&self, key: &u32) -> Option<V> {
        self.0.borrow_mut().remove(key)
    }

    pub(crate) fn get(&self, key: &u32) -> Option<V> {
        self.0.borrow().get(key).copied()
    }

    #[cfg(test)]
    pub(crate) fn contains_key(&self, key: &u32) -> bool {
        self.0.borrow().contains_key(key)
    }

    pub(crate) fn extend(&self, entries: impl IntoIterator<Item = (u32, V)>) {
        self.0.borrow_mut().extend(entries);
    }

    pub(crate) fn take_entries(&self) -> Vec<(u32, V)> {
        self.0.borrow_mut().drain().collect()
    }

    fn replace_from(&self, source: &Self) {
        *self.0.borrow_mut() = source.0.borrow().clone();
    }

    pub(crate) fn update(&self, key: u32, update: impl FnOnce(Option<V>) -> Option<V>) {
        let mut entries = self.0.borrow_mut();
        let value = update(entries.get(&key).copied());
        if let Some(value) = value {
            entries.insert(key, value);
        } else {
            entries.remove(&key);
        }
    }
}

#[derive(Debug, Clone)]
struct ClassicHeapAllocatorState {
    /// Identity of the process Memory Manager that claimed this allocator.
    owner_id: Option<usize>,
    /// Heap allocation pointer (grows upward from 0x200000).
    heap_ptr: u32,
    /// Free list: maps aligned_size to recycled addresses.
    free_blocks: HashMap<u32, Vec<u32>>,
    /// Logical allocation sizes keyed by guest address.
    alloc_sizes: HashMap<u32, u32>,
    /// Direct-loaded application image spans that heap allocations must skip.
    reserved_heap_ranges: Vec<(u32, u32)>,
    /// Live allocations adopted from those reserved image spans.
    adopted_image_allocations: HashSet<u32>,
    /// Capacity retained when a best-fit recycled block exceeds its request.
    alloc_bucket_sizes: HashMap<u32, u32>,
    /// Heap zones an application created with InitZone. Their blocks share
    /// the address-keyed size records above; only placement and recycling
    /// are per zone. Inside Macintosh: Memory (1992), pp. 2-86--2-87.
    sub_zones: Vec<ClassicSubZone>,
    /// `[start, end)` of each block of master pointers. Master pointers live
    /// in these nonrelocatable blocks rather than among the blocks they
    /// point to, so they never sit between a block and the space it could
    /// grow into. Inside Macintosh: Memory (1992), pp. 1-18--1-20 and 2-85--2-86.
    master_pointer_blocks: Vec<(u32, u32)>,
    /// Unused master pointer slots, lowest address first.
    free_master_pointers: BTreeSet<u32>,
    /// See `ProcessNativeMemoryManager::note_unprepared_fragment`.
    unprepared_fragments: BTreeSet<u32>,
}

/// A handle whose relocatable block moved, with its old and new data address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessHandleMove {
    pub(crate) handle: u32,
    pub(crate) old_ptr: u32,
    pub(crate) new_ptr: u32,
}

/// A relocatable block moved to make room for a growing nonrelocatable block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClassicBlockMove {
    pub(crate) old_ptr: u32,
    pub(crate) new_ptr: u32,
    pub(crate) size: u32,
}

/// One application-created heap zone: the memory from its first block to
/// `limit`, a bump pointer within it, and its own recycled blocks.
#[derive(Debug, Clone)]
struct ClassicSubZone {
    start: u32,
    first_block: u32,
    limit: u32,
    heap_ptr: u32,
    free_blocks: HashMap<u32, Vec<u32>>,
}

#[derive(Debug, Clone, Copy)]
enum ClassicAllocationPlanSource {
    Free {
        bucket: u32,
        retains_capacity: bool,
    },
    Bump {
        previous_heap_ptr: u32,
        next_heap_ptr: u32,
    },
}

#[derive(Debug, Clone, Copy)]
struct ClassicAllocationPlan {
    address: u32,
    requested_size: u32,
    aligned_size: u32,
    alignment: u32,
    heap_limit: u32,
    source: ClassicAllocationPlanSource,
}

impl ClassicAllocationPlan {
    fn capacity(self) -> u32 {
        match self.source {
            ClassicAllocationPlanSource::Free { bucket, .. } => bucket,
            ClassicAllocationPlanSource::Bump { .. } => self.aligned_size,
        }
    }
}

impl Default for ClassicHeapAllocatorState {
    fn default() -> Self {
        Self {
            owner_id: None,
            heap_ptr: 0x20_0000,
            free_blocks: HashMap::new(),
            alloc_sizes: HashMap::new(),
            reserved_heap_ranges: Vec::new(),
            adopted_image_allocations: HashSet::new(),
            alloc_bucket_sizes: HashMap::new(),
            sub_zones: Vec::new(),
            master_pointer_blocks: Vec::new(),
            free_master_pointers: BTreeSet::new(),
            unprepared_fragments: BTreeSet::new(),
        }
    }
}

/// Process-owned classic Memory Manager metadata shared by the 68K adapter
/// and native imports. `MacMemoryBus` only retains an adapter view so it can
/// materialize and access the guest bytes at the addresses selected here.
/// Detached process managers clone this state rather than sharing it. Inside
/// Macintosh: Memory (1992), pp. 2-19--2-21, 2-35--2-44.
#[derive(Debug, Clone, Default)]
pub(crate) struct SharedClassicHeapAllocator(Rc<RefCell<ClassicHeapAllocatorState>>);

impl SharedClassicHeapAllocator {
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn detached_clone_for_owner(&self, owner_id: usize) -> Self {
        let mut state = self.0.borrow().clone();
        state.owner_id = Some(owner_id);
        Self(Rc::new(RefCell::new(state)))
    }

    fn assert_can_claim_owner(&self, owner_id: usize) {
        if let Some(existing) = self.0.borrow().owner_id {
            assert_eq!(
                existing, owner_id,
                "cannot attach a classic heap owned by another process"
            );
        }
    }

    pub(crate) fn claim_owner(&self, owner_id: usize) {
        self.assert_can_claim_owner(owner_id);
        let mut state = self.0.borrow_mut();
        if state.owner_id.is_none() {
            state.owner_id = Some(owner_id);
        }
    }

    pub(crate) fn transfer_owner(&self, source_owner_id: usize, target_owner_id: usize) {
        let mut state = self.0.borrow_mut();
        assert_eq!(
            state.owner_id,
            Some(source_owner_id),
            "classic heap owner changed before process-manager handoff"
        );
        state.owner_id = Some(target_owner_id);
    }

    fn assert_owned_by(&self, owner_id: usize) {
        assert_eq!(
            self.0.borrow().owner_id,
            Some(owner_id),
            "classic heap owner changed before process-manager handoff"
        );
    }

    pub(crate) fn is_pristine(&self) -> bool {
        let state = self.0.borrow();
        state.heap_ptr == 0x20_0000
            && state.free_blocks.is_empty()
            && state.alloc_sizes.is_empty()
            && state.reserved_heap_ranges.is_empty()
            && state.alloc_bucket_sizes.is_empty()
            && state.sub_zones.is_empty()
            && state.master_pointer_blocks.is_empty()
    }

    pub(crate) fn replace_pristine_state_from(&self, source: &Self) {
        assert!(
            self.is_pristine(),
            "cannot replace active process-owned classic heap state"
        );
        self.replace_state_from(source);
    }

    pub(crate) fn replace_state_from(&self, source: &Self) {
        let owner_id = self.0.borrow().owner_id;
        let mut replacement = source.0.borrow().clone();
        replacement.owner_id = owner_id;
        *self.0.borrow_mut() = replacement;
    }

    pub(crate) fn allocation_size(&self, address: u32) -> Option<u32> {
        self.0.borrow().alloc_sizes.get(&address).copied()
    }

    pub(crate) fn allocation_capacity(&self, address: u32) -> Option<u32> {
        let state = self.0.borrow();
        let size = state.alloc_sizes.get(&address).copied()?;
        Some(
            state
                .alloc_bucket_sizes
                .get(&address)
                .copied()
                .unwrap_or_else(|| Self::allocation_bucket_size(size)),
        )
    }

    pub(crate) fn allocation_bucket_size(size: u32) -> u32 {
        ((size + 3) & !3).max(4)
    }

    fn checked_allocation_bucket_size(size: u32) -> Option<u32> {
        size.checked_add(3).map(|size| (size & !3).max(4))
    }

    fn can_reuse_bucket_for_request(bucket: u32, requested: u32) -> bool {
        let max_bucket = if requested <= 1024 {
            4096
        } else {
            requested.saturating_mul(2).saturating_add(4096)
        };
        bucket <= max_bucket
    }

    pub(crate) fn reserve_until(&self, end_addr: u32) {
        let aligned = (end_addr + 3) & !3;
        let mut state = self.0.borrow_mut();
        state.heap_ptr = state.heap_ptr.max(aligned);
    }

    pub(crate) fn reserve_range(&self, start_addr: u32, end_addr: u32) {
        let start = start_addr & !3;
        let end = (end_addr.saturating_add(3)) & !3;
        if start >= end {
            return;
        }
        let mut state = self.0.borrow_mut();
        state.reserved_heap_ranges.push((start, end));
        state.reserved_heap_ranges.sort_unstable();
    }

    /// Whether reservations cover every address in `[start_addr, end_addr)`,
    /// so no classic allocation can ever be placed there.
    pub(crate) fn range_is_reserved(&self, start_addr: u32, end_addr: u32) -> bool {
        let state = self.0.borrow();
        let mut covered = start_addr;
        for &(start, end) in &state.reserved_heap_ranges {
            if covered >= end_addr {
                break;
            }
            if start <= covered && covered < end {
                covered = end;
            }
        }
        covered >= end_addr
    }

    fn bump_allocation_address(
        state: &ClassicHeapAllocatorState,
        size: u32,
        alignment: u32,
    ) -> Option<(u32, u32)> {
        let mut ptr = state
            .heap_ptr
            .checked_add(alignment - 1)?
            & !(alignment - 1);
        loop {
            let new_ptr = ptr.checked_add(size)?;
            let overlap = state
                .reserved_heap_ranges
                .iter()
                .find(|&&(start, end)| ptr < end && new_ptr > start);
            if let Some(&(_, end)) = overlap {
                ptr = end.checked_add(alignment - 1)? & !(alignment - 1);
                continue;
            }
            return Some((ptr, new_ptr));
        }
    }

    fn range_overlaps_reserved(
        state: &ClassicHeapAllocatorState,
        address: u32,
        len: u32,
    ) -> bool {
        let Some(end) = address.checked_add(len) else {
            return true;
        };
        state
            .reserved_heap_ranges
            .iter()
            .any(|&(start, reserved_end)| address < reserved_end && start < end)
    }

    fn allocation_plan(
        &self,
        size: u32,
        alignment: u32,
        heap_limit: u32,
    ) -> Option<ClassicAllocationPlan> {
        let alignment = if alignment > 4 && alignment.is_power_of_two() {
            alignment
        } else {
            4
        };
        let aligned_size = Self::checked_allocation_bucket_size(size)?;
        let state = self.0.borrow();

        if let Some(blocks) = state.free_blocks.get(&aligned_size) {
            let address = if alignment == 4 {
                blocks
                    .iter()
                    .rev()
                    .copied()
                    .find(|&address| !Self::range_overlaps_reserved(&state, address, aligned_size))
            } else {
                blocks.iter().copied().find(|&address| {
                    address % alignment == 0
                        && !Self::range_overlaps_reserved(&state, address, aligned_size)
                })
            };
            if let Some(address) = address {
                return Some(ClassicAllocationPlan {
                    address,
                    requested_size: size,
                    aligned_size,
                    alignment,
                    heap_limit,
                    source: ClassicAllocationPlanSource::Free {
                        bucket: aligned_size,
                        retains_capacity: false,
                    },
                });
            }
        }

        let best = state
            .free_blocks
            .iter()
            .filter_map(|(&bucket, blocks)| {
                if bucket <= aligned_size
                    || blocks.is_empty()
                    || !Self::can_reuse_bucket_for_request(bucket, aligned_size)
                {
                    return None;
                }
                let address = if alignment == 4 {
                    blocks
                        .iter()
                        .rev()
                        .copied()
                        .find(|&address| !Self::range_overlaps_reserved(&state, address, bucket))
                } else {
                    blocks.iter().copied().find(|&address| {
                        address % alignment == 0
                            && !Self::range_overlaps_reserved(&state, address, bucket)
                    })
                }?;
                Some((bucket, address))
            })
            .min_by_key(|(bucket, _)| *bucket);
        if let Some((bucket, address)) = best {
            return Some(ClassicAllocationPlan {
                address,
                requested_size: size,
                aligned_size,
                alignment,
                heap_limit,
                source: ClassicAllocationPlanSource::Free {
                    bucket,
                    retains_capacity: true,
                },
            });
        }

        let (address, next_heap_ptr) =
            Self::bump_allocation_address(&state, aligned_size, alignment)?;
        if next_heap_ptr >= heap_limit {
            return None;
        }
        Some(ClassicAllocationPlan {
            address,
            requested_size: size,
            aligned_size,
            alignment,
            heap_limit,
            source: ClassicAllocationPlanSource::Bump {
                previous_heap_ptr: state.heap_ptr,
                next_heap_ptr,
            },
        })
    }

    fn commit_allocation_plan(&self, plan: ClassicAllocationPlan) -> bool {
        let mut state = self.0.borrow_mut();
        if state.alloc_sizes.contains_key(&plan.address)
            || Self::range_overlaps_reserved(&state, plan.address, plan.capacity())
        {
            return false;
        }

        let event = match plan.source {
            ClassicAllocationPlanSource::Free {
                bucket,
                retains_capacity,
            } => {
                let Some(blocks) = state.free_blocks.get_mut(&bucket) else {
                    return false;
                };
                let Some(index) = blocks.iter().position(|&address| address == plan.address)
                else {
                    return false;
                };
                blocks.swap_remove(index);
                if retains_capacity {
                    state.alloc_bucket_sizes.insert(plan.address, bucket);
                }
                if plan.alignment == 4 {
                    if retains_capacity {
                        "reuse-best"
                    } else {
                        "reuse-exact"
                    }
                } else if retains_capacity {
                    "reuse-best-aligned"
                } else {
                    "reuse-exact-aligned"
                }
            }
            ClassicAllocationPlanSource::Bump {
                previous_heap_ptr,
                next_heap_ptr,
            } => {
                if state.heap_ptr != previous_heap_ptr
                    || Self::bump_allocation_address(
                        &state,
                        plan.aligned_size,
                        plan.alignment,
                    ) != Some((plan.address, next_heap_ptr))
                    || next_heap_ptr >= plan.heap_limit
                {
                    return false;
                }
                state.heap_ptr = next_heap_ptr;
                if plan.alignment == 4 {
                    "bump"
                } else {
                    "bump-aligned"
                }
            }
        };

        state.alloc_sizes.insert(plan.address, plan.requested_size);
        crate::memory::bus::trace_alloc_event(
            event,
            plan.address,
            plan.requested_size,
            plan.aligned_size,
        );
        true
    }

    pub(crate) fn allocate(&self, size: u32, alignment: u32, heap_limit: u32) -> u32 {
        let Some(plan) = self.allocation_plan(size, alignment, heap_limit) else {
            return 0;
        };
        if self.commit_allocation_plan(plan) {
            plan.address
        } else {
            0
        }
    }

    pub(crate) fn heap_bump_ptr(&self) -> u32 {
        self.0.borrow().heap_ptr
    }

    /// Master pointers per block. The Memory Manager allocates a block of
    /// master pointers at launch and another whenever the free ones run out.
    /// Inside Macintosh: Memory (1992), pp. 1-18--1-20 and 2-85--2-86.
    const MASTER_POINTERS_PER_BLOCK: u32 = 1024;

    /// The master pointers handed out from master pointer blocks and not
    /// yet freed.
    pub(crate) fn live_master_pointers(&self) -> Vec<u32> {
        let state = self.0.borrow();
        state
            .master_pointer_blocks
            .iter()
            .flat_map(|&(start, end)| (start..end).step_by(4))
            .filter(|slot| state.alloc_sizes.contains_key(slot))
            .collect()
    }

    fn in_master_pointer_block(state: &ClassicHeapAllocatorState, address: u32) -> bool {
        state
            .master_pointer_blocks
            .iter()
            .any(|&(start, end)| start <= address && address < end)
    }

    /// Allocate a master pointer slot in the application heap, adding a block
    /// of master pointers when none is free. Falls back to a lone four-byte
    /// block when a whole master pointer block no longer fits.
    pub(crate) fn allocate_master_pointer(&self, heap_limit: u32) -> u32 {
        if self.0.borrow().free_master_pointers.is_empty() {
            let block_size = Self::MASTER_POINTERS_PER_BLOCK * 4;
            let block = self.allocate(block_size, 4, heap_limit);
            if block == 0 {
                return self.allocate(4, 4, heap_limit);
            }
            let mut state = self.0.borrow_mut();
            state.alloc_sizes.remove(&block);
            let capacity = state
                .alloc_bucket_sizes
                .remove(&block)
                .unwrap_or(block_size);
            let end = block + capacity;
            state.master_pointer_blocks.push((block, end));
            state.free_master_pointers.extend((block..end).step_by(4));
        }
        let mut state = self.0.borrow_mut();
        let Some(slot) = state.free_master_pointers.pop_first() else {
            return 0;
        };
        state.alloc_sizes.insert(slot, 4);
        crate::memory::bus::trace_alloc_event("master", slot, 4, 4);
        slot
    }

    /// Place a nonrelocatable block low in the heap by moving one relocatable
    /// block up, as the Memory Manager moves relocatable blocks to keep
    /// nonrelocatable ones together at the bottom of the zone. Applies only
    /// when no free block can take the request; the lowest block that
    /// `movable` accepts and that is big enough, but not wastefully so,
    /// moves to the top of the heap and the new block takes its place, with
    /// any rest of its space left free. Returns `None`, leaving the heap
    /// unchanged, when no such block exists or the move would cross
    /// `heap_limit`. Inside Macintosh: Memory (1992), pp. 1-18--1-20 and
    /// 2-36--2-37.
    pub(crate) fn place_nonrelocatable_low(
        &self,
        size: u32,
        heap_limit: u32,
        mut movable: impl FnMut(u32) -> bool,
    ) -> Option<(u32, ClassicBlockMove)> {
        let aligned = Self::checked_allocation_bucket_size(size)?;
        let fits =
            |bucket: u32| bucket >= aligned && Self::can_reuse_bucket_for_request(bucket, aligned);
        let usable = |state: &ClassicHeapAllocatorState, block: u32, len: u32| {
            !Self::range_overlaps_reserved(state, block, len)
                && !Self::in_master_pointer_block(state, block)
                && !state
                    .sub_zones
                    .iter()
                    .any(|zone| zone.start <= block && block < zone.limit)
        };
        // Choose the block under a shared borrow; the heap changes only once
        // a relocation is certain.
        let (block, block_size, capacity, new_ptr, next_heap_ptr) = {
            let state = self.0.borrow();
            if state.free_blocks.iter().any(|(&bucket, blocks)| {
                fits(bucket) && blocks.iter().any(|&block| usable(&state, block, bucket))
            }) {
                return None;
            }
            let mut candidates: Vec<(u32, u32, u32)> = state
                .alloc_sizes
                .iter()
                .filter_map(|(&block, &block_size)| {
                    let capacity = state
                        .alloc_bucket_sizes
                        .get(&block)
                        .copied()
                        .unwrap_or_else(|| Self::allocation_bucket_size(block_size));
                    (fits(capacity)
                        && block.saturating_add(capacity) <= state.heap_ptr
                        && !state.adopted_image_allocations.contains(&block)
                        && usable(&state, block, capacity))
                    .then_some((block, block_size, capacity))
                })
                .collect();
            candidates.sort_unstable();
            let &(block, block_size, capacity) =
                candidates.iter().find(|&&(block, _, _)| movable(block))?;
            let (new_ptr, next_heap_ptr) = Self::bump_allocation_address(&state, capacity, 4)?;
            if next_heap_ptr >= heap_limit {
                return None;
            }
            (block, block_size, capacity, new_ptr, next_heap_ptr)
        };

        let mut state = self.0.borrow_mut();
        forget_unprepared_fragments(&mut state.unprepared_fragments, block, capacity);
        state.heap_ptr = next_heap_ptr;
        state.alloc_sizes.remove(&block);
        state.alloc_bucket_sizes.remove(&block);
        state.alloc_sizes.insert(new_ptr, block_size);
        if capacity != Self::allocation_bucket_size(block_size) {
            state.alloc_bucket_sizes.insert(new_ptr, capacity);
        }
        state.alloc_sizes.insert(block, size);
        if capacity > aligned {
            state
                .free_blocks
                .entry(capacity - aligned)
                .or_default()
                .push(block + aligned);
        }
        drop(state);
        crate::memory::bus::trace_alloc_event("low", block, size, aligned);
        Some((
            block,
            ClassicBlockMove {
                old_ptr: block,
                new_ptr,
                size: block_size,
            },
        ))
    }

    /// Grow a block in place to `new_size`, moving relocatable blocks out of
    /// the way. The memory after the block must be free, beyond the bump
    /// pointer, or held by blocks that `movable` accepts; anything else (a
    /// nonrelocatable or locked block, a master pointer block, a reserved
    /// range, an application zone or memory the allocator does not track)
    /// leaves the heap unchanged and returns `None`. Moved blocks go to new
    /// space above every existing block, so the caller can copy each one from
    /// its old address before anything is written to the grown block. Inside
    /// Macintosh: Memory (1992), pp. 1-18--1-20 and 2-42--2-43.
    pub(crate) fn grow_allocation_in_place(
        &self,
        address: u32,
        new_size: u32,
        heap_limit: u32,
        mut movable: impl FnMut(u32) -> bool,
    ) -> Option<Vec<ClassicBlockMove>> {
        let mut state = self.0.borrow().clone();
        let old_size = state.alloc_sizes.get(&address).copied()?;
        let capacity = state
            .alloc_bucket_sizes
            .get(&address)
            .copied()
            .unwrap_or_else(|| Self::allocation_bucket_size(old_size));
        let new_capacity = Self::checked_allocation_bucket_size(new_size)?;
        if new_capacity <= capacity {
            return None;
        }
        let start = address.checked_add(capacity)?;
        let end = address.checked_add(new_capacity)?;
        if state
            .sub_zones
            .iter()
            .any(|zone| zone.start < end && address < zone.limit)
            || Self::range_overlaps_reserved(&state, start, end - start)
            || state
                .master_pointer_blocks
                .iter()
                .any(|&(block_start, block_end)| block_start < end && start < block_end)
        {
            return None;
        }

        let capacity_of = |state: &ClassicHeapAllocatorState, block: u32, size: u32| {
            state
                .alloc_bucket_sizes
                .get(&block)
                .copied()
                .unwrap_or_else(|| Self::allocation_bucket_size(size))
        };
        let mut blockers: Vec<(u32, u32, u32)> = state
            .alloc_sizes
            .iter()
            .filter(|&(&block, _)| block != address)
            .map(|(&block, &size)| (block, size, capacity_of(&state, block, size)))
            .filter(|&(block, _, block_capacity)| {
                block < end && start < block.saturating_add(block_capacity)
            })
            .collect();
        blockers.sort_unstable();
        if blockers
            .iter()
            .any(|&(block, _, _)| block < start || !movable(block))
        {
            return None;
        }

        // Every byte of the range must be accounted for: a blocker about to
        // move, a free block, or untouched memory at or above the bump pointer.
        let mut covering: Vec<(u32, u32)> = blockers
            .iter()
            .map(|&(block, _, block_capacity)| (block, block + block_capacity))
            .collect();
        for (&bucket, blocks) in &state.free_blocks {
            for &block in blocks {
                if block < end && start < block.saturating_add(bucket) {
                    if block < start {
                        return None;
                    }
                    covering.push((block, block + bucket));
                }
            }
        }
        covering.push((state.heap_ptr, u32::MAX));
        covering.sort_unstable();
        let mut covered = start;
        for (from, to) in covering {
            if covered >= end {
                break;
            }
            if from > covered {
                return None;
            }
            covered = covered.max(to);
        }
        if covered < end {
            return None;
        }

        // Claim the range: drop the free blocks inside it, keep their tails.
        let mut tails = Vec::new();
        for (&bucket, blocks) in state.free_blocks.iter_mut() {
            blocks.retain(|&block| {
                let block_end = block + bucket;
                if block < end && start < block_end {
                    if block_end > end {
                        tails.push((end, block_end - end));
                    }
                    false
                } else {
                    true
                }
            });
        }
        for &(block, _, block_capacity) in &blockers {
            forget_unprepared_fragments(&mut state.unprepared_fragments, block, block_capacity);
            state.alloc_sizes.remove(&block);
            state.alloc_bucket_sizes.remove(&block);
            state.adopted_image_allocations.remove(&block);
            let block_end = block + block_capacity;
            if block_end > end {
                tails.push((end, block_end - end));
            }
        }
        for (tail, len) in tails {
            state.free_blocks.entry(len).or_default().push(tail);
        }
        if end >= heap_limit {
            return None;
        }
        state.heap_ptr = state.heap_ptr.max(end);

        let mut moves = Vec::with_capacity(blockers.len());
        for &(block, size, block_capacity) in &blockers {
            let (new_ptr, next_heap_ptr) =
                Self::bump_allocation_address(&state, block_capacity, 4)?;
            if next_heap_ptr >= heap_limit {
                return None;
            }
            state.heap_ptr = next_heap_ptr;
            state.alloc_sizes.insert(new_ptr, size);
            if block_capacity != Self::allocation_bucket_size(size) {
                state.alloc_bucket_sizes.insert(new_ptr, block_capacity);
            }
            moves.push(ClassicBlockMove {
                old_ptr: block,
                new_ptr,
                size,
            });
        }
        state.alloc_sizes.insert(address, new_size);
        state.alloc_bucket_sizes.insert(address, new_capacity);
        *self.0.borrow_mut() = state;
        crate::memory::bus::trace_alloc_event("grow", address, new_size, new_capacity);
        Some(moves)
    }

    pub(crate) fn can_adopt_reserved_image_allocation(&self, address: u32, size: u32) -> bool {
        let Some(capacity) = Self::checked_allocation_bucket_size(size) else {
            return false;
        };
        let Some(end) = address.checked_add(capacity) else {
            return false;
        };
        let state = self.0.borrow();
        address & 1 == 0
            && state
                .reserved_heap_ranges
                .iter()
                .any(|&(start, stop)| start <= address && end <= stop)
            && state.alloc_sizes.iter().all(|(&other, &length)| {
                let other_capacity = state
                    .alloc_bucket_sizes
                    .get(&other)
                    .copied()
                    .unwrap_or_else(|| Self::allocation_bucket_size(length));
                end <= other || address >= other.saturating_add(other_capacity)
            })
    }

    /// Adopt a direct-loaded block inside an already reserved application image.
    /// Its bytes stay in place; ordinary handle size, resize and disposal now
    /// operate on the same allocation that the Segment Loader executes.
    pub(crate) fn adopt_reserved_allocation(&self, address: u32, size: u32) {
        let capacity = Self::checked_allocation_bucket_size(size).expect("CODE size overflow");
        let end = address
            .checked_add(capacity)
            .expect("CODE address overflow");
        let mut state = self.0.borrow_mut();
        // CODE 0 follows the A5 world, whose size may be only word-aligned.
        // Keep its original executable address; ordinary heap allocations
        // still use their usual four-byte alignment.
        assert_eq!(address & 1, 0, "CODE allocation must be word-aligned");
        assert!(
            state
                .reserved_heap_ranges
                .iter()
                .any(|&(start, stop)| { start <= address && end <= stop }),
            "CODE allocation must lie inside the reserved image"
        );
        if state.adopted_image_allocations.contains(&address)
            && state.alloc_sizes.get(&address).copied() == Some(size)
        {
            return;
        }
        assert!(
            state.alloc_sizes.iter().all(|(&other, &length)| {
                let other_capacity = state
                    .alloc_bucket_sizes
                    .get(&other)
                    .copied()
                    .unwrap_or_else(|| Self::allocation_bucket_size(length));
                end <= other || address >= other.saturating_add(other_capacity)
            }),
            "CODE allocation overlaps a live heap block"
        );
        state.adopted_image_allocations.insert(address);
        state.alloc_sizes.insert(address, size);
        state.alloc_bucket_sizes.insert(address, capacity);
    }

    pub(crate) fn set_allocation_size(&self, address: u32, size: u32) {
        let mut state = self.0.borrow_mut();
        if let Some(old_size) = state.alloc_sizes.get(&address).copied() {
            let capacity = state
                .alloc_bucket_sizes
                .get(&address)
                .copied()
                .unwrap_or_else(|| Self::allocation_bucket_size(old_size));
            state.alloc_bucket_sizes.insert(address, capacity);
            state.alloc_sizes.insert(address, size);
        }
    }

    pub(crate) fn free(&self, address: u32) {
        if address == 0 {
            return;
        }
        let mut state = self.0.borrow_mut();
        if Self::in_master_pointer_block(&state, address) {
            if state.alloc_sizes.remove(&address).is_some() {
                state.free_master_pointers.insert(address);
                crate::memory::bus::trace_alloc_event("free-master", address, 4, 4);
            }
            return;
        }
        state.adopted_image_allocations.remove(&address);
        if let Some(size) = state.alloc_sizes.remove(&address) {
            let bucket = state
                .alloc_bucket_sizes
                .remove(&address)
                .unwrap_or_else(|| Self::allocation_bucket_size(size));
            if let Some(zone) = state
                .sub_zones
                .iter_mut()
                .find(|zone| zone.first_block <= address && address < zone.limit)
            {
                zone.free_blocks.entry(bucket).or_default().push(address);
            } else {
                state.free_blocks.entry(bucket).or_default().push(address);
                // Disposing of the memory a zone was built in discards the
                // zone and everything still allocated in it.
                let end = address.saturating_add(bucket);
                Self::drop_sub_zones_within(&mut state, address, end);
            }
            forget_unprepared_fragments(&mut state.unprepared_fragments, address, bucket);
            crate::memory::bus::trace_alloc_event("free", address, size, bucket);
        }
    }

    const SUB_ZONE_HEADER_SIZE: u32 = 52;

    fn drop_sub_zones_within(state: &mut ClassicHeapAllocatorState, start: u32, end: u32) {
        let dropped: Vec<(u32, u32)> = state
            .sub_zones
            .iter()
            .filter(|zone| zone.start < end && start < zone.limit)
            .map(|zone| (zone.start, zone.limit))
            .collect();
        if dropped.is_empty() {
            return;
        }
        state
            .sub_zones
            .retain(|zone| !(zone.start < end && start < zone.limit));
        for (zone_start, zone_limit) in dropped {
            let inside = |address: u32| zone_start <= address && address < zone_limit;
            state.alloc_sizes.retain(|&address, _| !inside(address));
            forget_unprepared_fragments(
                &mut state.unprepared_fragments,
                zone_start,
                zone_limit - zone_start,
            );
            state.alloc_bucket_sizes.retain(|&address, _| !inside(address));
            state
                .reserved_heap_ranges
                .retain(|&range| range != (zone_start & !3, zone_limit.saturating_add(3) & !3));
        }
    }

    /// Start (or restart) an application heap zone over `[start, limit)`.
    /// Any zone already overlapping that memory is discarded with its blocks,
    /// as reinitialising a zone does. The range is reserved so the
    /// application heap never places a block inside it.
    pub(crate) fn register_sub_zone(&self, start: u32, limit: u32) -> bool {
        let first_block = start.saturating_add(Self::SUB_ZONE_HEADER_SIZE + 3) & !3;
        if limit <= first_block.saturating_add(8) {
            return false;
        }
        let mut state = self.0.borrow_mut();
        Self::drop_sub_zones_within(&mut state, start, limit);
        state.sub_zones.push(ClassicSubZone {
            start,
            first_block,
            limit,
            heap_ptr: first_block,
            free_blocks: HashMap::new(),
        });
        let reserved = (start & !3, limit.saturating_add(3) & !3);
        state.reserved_heap_ranges.push(reserved);
        state.reserved_heap_ranges.sort_unstable();
        true
    }

    /// The start of the application zone whose header is at `zone`, if any.
    pub(crate) fn sub_zone_at(&self, zone: u32) -> Option<u32> {
        self.0
            .borrow()
            .sub_zones
            .iter()
            .any(|candidate| candidate.start == zone)
            .then_some(zone)
    }

    /// The application zone whose memory contains `address`, if any.
    pub(crate) fn sub_zone_containing(&self, address: u32) -> Option<u32> {
        self.0
            .borrow()
            .sub_zones
            .iter()
            .find(|zone| zone.start <= address && address < zone.limit)
            .map(|zone| zone.start)
    }

    /// Total free bytes and the largest block that could be allocated in an
    /// application zone (FreeMem and MaxMem for that zone).
    pub(crate) fn sub_zone_free_space(&self, zone: u32) -> Option<(u32, u32)> {
        let state = self.0.borrow();
        let zone = state.sub_zones.iter().find(|candidate| candidate.start == zone)?;
        let tail = zone.limit.saturating_sub(zone.heap_ptr).saturating_sub(4) & !3;
        let mut total = tail;
        let mut largest = tail;
        for (&bucket, blocks) in &zone.free_blocks {
            total = total.saturating_add(bucket.saturating_mul(blocks.len() as u32));
            if !blocks.is_empty() {
                largest = largest.max(bucket);
            }
        }
        Some((total, largest))
    }

    /// Allocate a block inside an application zone: an exact or close
    /// recycled block first, then fresh space below the zone's limit.
    pub(crate) fn allocate_in_sub_zone(&self, zone: u32, size: u32) -> u32 {
        let Some(aligned_size) = Self::checked_allocation_bucket_size(size) else {
            return 0;
        };
        let mut state = self.0.borrow_mut();
        let Some(index) = state.sub_zones.iter().position(|candidate| candidate.start == zone)
        else {
            return 0;
        };
        let chosen = {
            let zone = &state.sub_zones[index];
            if zone.free_blocks.get(&aligned_size).is_some_and(|blocks| !blocks.is_empty()) {
                Some(aligned_size)
            } else {
                zone.free_blocks
                    .iter()
                    .filter(|(&bucket, blocks)| {
                        bucket > aligned_size
                            && !blocks.is_empty()
                            && Self::can_reuse_bucket_for_request(bucket, aligned_size)
                    })
                    .map(|(&bucket, _)| bucket)
                    .min()
            }
        };
        let address = if let Some(bucket) = chosen {
            let zone = &mut state.sub_zones[index];
            let address = zone.free_blocks.get_mut(&bucket).and_then(Vec::pop).unwrap_or(0);
            if address != 0 && bucket != aligned_size {
                state.alloc_bucket_sizes.insert(address, bucket);
            }
            address
        } else {
            let zone = &mut state.sub_zones[index];
            let address = zone.heap_ptr;
            match address.checked_add(aligned_size) {
                Some(end) if end <= zone.limit => {
                    zone.heap_ptr = end;
                    address
                }
                _ => 0,
            }
        };
        if address != 0 {
            state.alloc_sizes.insert(address, size);
            crate::memory::bus::trace_alloc_event("zone", address, size, aligned_size);
        }
        address
    }
}

/// Architecture-neutral Memory Manager metadata for one Macintosh process.
///
/// Guest addresses, rather than CPU adapter records, identify relocatable
/// blocks. Keeping the reverse master-pointer index and handle state here
/// gives 68K traps and native imports one canonical registry as allocation
/// itself moves behind this process-level boundary. Inside Macintosh: Memory
/// (1992), pp. 2-12, 2-40--2-41.
#[derive(Debug, Default)]
pub(crate) struct ProcessMemoryManager {
    native: ProcessNativeMemoryManager,
}

/// Canonical architecture-neutral allocation state used directly by native
/// imports and by the classic Memory Manager bridge.
#[derive(Debug, Default)]
pub(crate) struct ProcessNativeMemoryManager {
    classic_owner: Rc<()>,
    classic_allocator: Option<SharedClassicHeapAllocator>,
    /// Canonical upper bound for classic allocations in this process. The
    /// adapter bus supplies it once at attachment; detached managers retain
    /// the same ceiling even when their byte adapter is recreated.
    classic_heap_limit: Option<u32>,
    ptr_to_handle: SharedProcessMap<u32>,
    handle_state_bits: SharedProcessMap<u8>,
    handle_high_locked: SharedProcessMap<bool>,
    native_handle_ptrs: HashSet<u32>,
    native_handles: HashSet<u32>,
    native_allocations: Vec<ProcessHandleRecord>,
    native_allocator: Option<ProcessNativeAllocatorState>,
    native_allocator_dirty: bool,
    /// Process-owned application heap limit exposed by GetApplLimit and
    /// SetApplLimit. This is deliberately separate from the native allocator
    /// ceiling: the PowerPC Memory Manager uses the latter to protect its
    /// fixed stack mapping, while the former is the guest-visible boundary
    /// between heap growth and stack space. Inside Macintosh: Memory (1992),
    /// pp. 2-83--2-85; PowerPC System Software (1994), pp. 1-60, 1-69--1-70.
    application_heap_limit: Option<u32>,
}

impl std::ops::Deref for ProcessMemoryManager {
    type Target = ProcessNativeMemoryManager;

    fn deref(&self) -> &Self::Target {
        &self.native
    }
}

impl std::ops::DerefMut for ProcessMemoryManager {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.native
    }
}

/// Shared ownership handle for one process's architecture-neutral Memory Manager.
///
/// CPU adapters retain this handle across execution slices. Allocator operations
/// take a short mutable manager borrow, while handle indexes remain independently
/// borrowable for reentrant cross-ISA callbacks. The runner serializes adapters.
#[derive(Debug, Clone)]
pub(crate) struct SharedProcessMemoryManager {
    manager: Rc<RefCell<ProcessMemoryManager>>,
    /// Reverse handle index used by RecoverHandle. Inside Macintosh Volume V
    /// (1986), p. V-579.
    ptr_to_handle: SharedProcessMap<u32>,
    /// Guest-visible lock, purge, and resource bits indexed by master pointer.
    /// Inside Macintosh: Memory (1992), pp. 2-46--2-49.
    handle_state_bits: SharedProcessMap<u8>,
    /// Native `HLockHi` placement state, kept separately from the master
    /// pointer's lock, purge, and resource bits. Inside Macintosh: Memory
    /// (1992), pp. 2-46--2-49, 2-58--2-59.
    handle_high_locked: SharedProcessMap<bool>,
}

impl Default for SharedProcessMemoryManager {
    fn default() -> Self {
        Self::from_manager(ProcessMemoryManager::default())
    }
}

impl ProcessNativeMemoryManager {
    const NATIVE_HEAP_ALIGNMENT: u32 = 16;
    const MEM_FULL_ERR: i16 = -108;
    const NIL_HANDLE_ERR: i16 = -109;
    const MEM_WZ_ERR: i16 = -111;
    const MEM_PUR_ERR: i16 = -112;
    const NO_ERR: i16 = 0;
    const PARAM_ERR: i16 = -50;

    pub(crate) fn detached_clone(&self) -> Self {
        let classic_owner = Rc::new(());
        let classic_owner_id = Rc::as_ptr(&classic_owner) as usize;
        Self {
            classic_owner,
            classic_allocator: self
                .classic_allocator
                .as_ref()
                .map(|allocator| allocator.detached_clone_for_owner(classic_owner_id)),
            classic_heap_limit: self.classic_heap_limit,
            ptr_to_handle: self.ptr_to_handle.detached_clone(),
            handle_state_bits: self.handle_state_bits.detached_clone(),
            handle_high_locked: self.handle_high_locked.detached_clone(),
            native_handle_ptrs: self.native_handle_ptrs.clone(),
            native_handles: self.native_handles.clone(),
            native_allocations: self.native_allocations.clone(),
            native_allocator: self.native_allocator.clone(),
            native_allocator_dirty: self.native_allocator_dirty,
            application_heap_limit: self.application_heap_limit,
        }
    }

    pub(crate) fn restore_native_snapshot(&mut self, snapshot: Self) {
        match (&self.classic_allocator, snapshot.classic_allocator) {
            (Some(current), Some(snapshot)) => current.replace_state_from(&snapshot),
            (None, Some(snapshot)) => {
                self.classic_allocator = Some(
                    snapshot.detached_clone_for_owner(Rc::as_ptr(&self.classic_owner) as usize),
                );
            }
            (Some(current), None) => {
                current.replace_state_from(&SharedClassicHeapAllocator::default());
                self.classic_allocator = None;
            }
            (None, None) => {}
        }
        self.classic_heap_limit = snapshot.classic_heap_limit;
        self.ptr_to_handle.replace_from(&snapshot.ptr_to_handle);
        self.handle_state_bits
            .replace_from(&snapshot.handle_state_bits);
        self.handle_high_locked
            .replace_from(&snapshot.handle_high_locked);
        self.native_handle_ptrs = snapshot.native_handle_ptrs;
        self.native_handles = snapshot.native_handles;
        self.native_allocations = snapshot.native_allocations;
        self.native_allocator = snapshot.native_allocator;
        self.native_allocator_dirty = snapshot.native_allocator_dirty;
        self.application_heap_limit = snapshot.application_heap_limit;
    }

    fn commit_empty_native_handle(&mut self, record: ProcessHandleRecord) {
        if record.ptr != 0 {
            self.ptr_to_handle.remove(&record.ptr);
            self.native_handle_ptrs.remove(&record.ptr);
        }
        self.set_native_allocation_record(ProcessHandleRecord {
            handle: record.handle,
            ptr: 0,
            size: 0,
            capacity: 0,
        });
        if let Some(allocator) = &mut self.native_allocator {
            if record.ptr != 0 {
                allocator.release_ptr_block(record.ptr, record.capacity);
            }
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
    }

    pub(crate) fn empty_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
    ) -> i16 {
        let Some(record) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if self.state_for_handle(handle).unwrap_or(0) & 0x80 != 0 {
            self.set_native_mem_error(Self::MEM_PUR_ERR);
            return Self::MEM_PUR_ERR;
        }
        if PpcMemory::read_u32_be(memory, handle) != Some(record.ptr)
            || PpcMemory::write_u32_be(memory, handle, 0).is_none()
        {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }
        self.commit_empty_native_handle(record);
        Self::NO_ERR
    }
}

impl SharedProcessMemoryManager {
    fn from_manager(manager: ProcessMemoryManager) -> Self {
        let ptr_to_handle = manager.ptr_to_handle.clone();
        let handle_state_bits = manager.handle_state_bits.clone();
        let handle_high_locked = manager.handle_high_locked.clone();
        Self {
            manager: Rc::new(RefCell::new(manager)),
            ptr_to_handle,
            handle_state_bits,
            handle_high_locked,
        }
    }

    pub(crate) fn borrow(&self) -> std::cell::Ref<'_, ProcessMemoryManager> {
        self.manager.borrow()
    }

    pub(crate) fn borrow_mut(&self) -> RefMut<'_, ProcessMemoryManager> {
        self.manager.borrow_mut()
    }

    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.manager, &other.manager)
    }

    pub(crate) fn track_handle_ptr(&self, ptr: u32, handle: u32) -> Option<u32> {
        self.ptr_to_handle.insert(ptr, handle)
    }

    pub(crate) fn untrack_handle_ptr(&self, ptr: u32) -> Option<u32> {
        self.ptr_to_handle.remove(&ptr)
    }

    pub(crate) fn handle_for_ptr(&self, ptr: u32) -> Option<u32> {
        self.ptr_to_handle.get(&ptr)
    }

    #[cfg(test)]
    pub(crate) fn has_handle_ptr(&self, ptr: u32) -> bool {
        self.ptr_to_handle.contains_key(&ptr)
    }

    #[cfg(test)]
    pub(crate) fn set_handle_state(&self, handle: u32, state: u8) {
        if handle != 0 {
            self.handle_state_bits.insert(handle, state);
            if state & 0x80 == 0 {
                self.handle_high_locked.remove(&handle);
            }
        }
    }

    pub(crate) fn remove_handle_state(&self, handle: u32) -> Option<u8> {
        self.handle_high_locked.remove(&handle);
        self.handle_state_bits.remove(&handle)
    }

    pub(crate) fn handle_state(&self, handle: u32) -> Option<u8> {
        self.handle_state_bits.get(&handle)
    }

    /// Whether setting the resource bit would leave all handle metadata unchanged.
    pub(crate) fn resource_handle_state_is_stable(&self, handle: u32) -> Option<u8> {
        let state = self.handle_state_bits.get(&handle)?;
        if state & 0x20 == 0
            || (state & 0x80 == 0 && self.handle_high_locked.get(&handle).is_some())
        {
            return None;
        }
        Some(state)
    }

    pub(crate) fn update_handle_state(
        &self,
        handle: u32,
        update: impl FnOnce(Option<u8>) -> Option<u8>,
    ) {
        let mut updated = None;
        self.handle_state_bits.update(handle, |state| {
            updated = update(state);
            updated
        });
        if updated.is_none_or(|state| state & 0x80 == 0) {
            self.handle_high_locked.remove(&handle);
        }
    }

    #[cfg(test)]
    pub(crate) fn has_handle_state(&self, handle: u32) -> bool {
        self.handle_state_bits.contains_key(&handle)
    }

    /// Copy process Memory Manager metadata without retaining adapter sharing.
    ///
    /// A cloned CPU adapter represents a detached execution snapshot, so its
    /// allocation records and handle metadata must evolve independently.
    pub(crate) fn detached_clone(&self) -> Self {
        Self::from_manager(self.manager.borrow().detached_clone())
    }
}

impl ProcessMemoryManager {
    #[cfg(test)]
    const MEM_FULL_ERR: i16 = ProcessNativeMemoryManager::MEM_FULL_ERR;
    #[cfg(test)]
    const NIL_HANDLE_ERR: i16 = ProcessNativeMemoryManager::NIL_HANDLE_ERR;
    #[cfg(test)]
    const MEM_PUR_ERR: i16 = ProcessNativeMemoryManager::MEM_PUR_ERR;
    #[cfg(test)]
    const NO_ERR: i16 = ProcessNativeMemoryManager::NO_ERR;
    #[cfg(test)]
    const PARAM_ERR: i16 = ProcessNativeMemoryManager::PARAM_ERR;

    pub(crate) fn detached_clone(&self) -> Self {
        Self {
            native: self.native.detached_clone(),
        }
    }

    pub(crate) fn has_native_allocator(&self) -> bool {
        self.native_allocator.is_some()
    }

    pub(crate) fn native_mut(&mut self) -> &mut ProcessNativeMemoryManager {
        &mut self.native
    }

    #[cfg(test)]
    pub(crate) fn restore_native_snapshot(&mut self, snapshot: Self) {
        self.native.restore_native_snapshot(snapshot.native);
    }
}

impl ProcessNativeMemoryManager {
    /// Adopt the classic heap used by the process's 68K memory-bus adapter.
    ///
    /// The first attached bus contributes its live launch-time allocator;
    /// later adapters attach to that same process-owned state. A populated
    /// adapter must already expose this process's guest RAM; this handoff moves
    /// allocator metadata, not guest bytes. Inside Macintosh: Memory (1992),
    /// pp. 2-19--2-21.
    pub(crate) fn attach_classic_memory_bus(&mut self, bus: &mut MacMemoryBus) {
        let owner_id = Rc::as_ptr(&self.classic_owner) as usize;
        let bus_allocator = bus.shared_classic_heap_allocator();
        let bus_heap_limit = bus.classic_heap_limit();

        if let Some(heap_limit) = self.classic_heap_limit {
            assert_eq!(
                heap_limit, bus_heap_limit,
                "cannot attach a classic bus with a different heap ceiling"
            );
        }

        bus_allocator.assert_can_claim_owner(owner_id);
        let bus_is_pristine = bus_allocator.is_pristine();
        if let Some(allocator) = self.classic_allocator.as_ref() {
            if !allocator.ptr_eq(&bus_allocator) {
                assert!(
                    allocator.is_pristine() || bus_is_pristine,
                    "cannot attach two populated classic heap allocators"
                );
            }
        }
        bus_allocator.claim_owner(owner_id);

        if let Some(allocator) = &self.classic_allocator {
            if allocator.ptr_eq(&bus_allocator) {
                return;
            }
            if allocator.is_pristine() && !bus_is_pristine {
                allocator.replace_pristine_state_from(&bus_allocator);
                bus.replace_adopted_classic_heap_allocator(allocator.clone());
            } else {
                bus.attach_classic_heap_allocator(allocator.clone());
            }
        } else {
            self.classic_allocator = Some(bus_allocator);
        }
        self.classic_heap_limit = Some(bus_heap_limit);
    }

    fn assert_classic_memory_bus_attached(&self, bus: &MacMemoryBus) {
        let allocator = self
            .classic_allocator
            .as_ref()
            .expect("classic Memory Manager operation requires an attached bus");
        assert!(
            allocator.ptr_eq(&bus.shared_classic_heap_allocator()),
            "classic Memory Manager operation used a detached bus"
        );
    }

    /// Choose where a classic block goes. A new block belongs to the
    /// current zone (`TheZone`); a block replacing an existing handle's
    /// storage stays in the zone that holds the handle. Blocks outside any
    /// application-created zone use the application heap allocator.
    /// Inside Macintosh: Memory (1992), pp. 2-17--2-19, 2-80.
    fn place_classic_block(
        &self,
        bus: &MacMemoryBus,
        size: u32,
        ceiling: u32,
        owner: Option<u32>,
    ) -> u32 {
        let allocator = self.classic_allocator();
        let zone = match owner {
            Some(address) => allocator.sub_zone_containing(address),
            None => allocator.sub_zone_at(bus.read_long(crate::memory::globals::addr::THE_ZONE)),
        };
        match zone {
            Some(zone) => allocator.allocate_in_sub_zone(zone, size),
            None => allocator.allocate(size, 4, ceiling),
        }
    }

    /// Place a master pointer: in an application-created zone `TheZone`
    /// names as an ordinary block, otherwise in a master pointer block.
    fn place_classic_master_pointer(&self, bus: &MacMemoryBus, ceiling: u32) -> u32 {
        let allocator = self.classic_allocator();
        match allocator.sub_zone_at(bus.read_long(crate::memory::globals::addr::THE_ZONE)) {
            Some(zone) => allocator.allocate_in_sub_zone(zone, 4),
            None => allocator.allocate_master_pointer(ceiling),
        }
    }

    /// The application-created zone `TheZone` names, if any.
    pub(crate) fn current_classic_sub_zone(&self, bus: &MacMemoryBus) -> Option<u32> {
        self.classic_allocator
            .as_ref()?
            .sub_zone_at(bus.read_long(crate::memory::globals::addr::THE_ZONE))
    }

    /// The application-created zone containing `address`, if any.
    pub(crate) fn classic_sub_zone_containing(&self, address: u32) -> Option<u32> {
        self.classic_allocator.as_ref()?.sub_zone_containing(address)
    }

    /// FreeMem/MaxMem for an application-created zone.
    pub(crate) fn classic_sub_zone_free_space(&self, zone: u32) -> Option<(u32, u32)> {
        self.classic_allocator.as_ref()?.sub_zone_free_space(zone)
    }

    /// Make `[start, limit)` an application-created zone (InitZone).
    pub(crate) fn register_classic_sub_zone(&self, start: u32, limit: u32) -> bool {
        self.classic_allocator
            .as_ref()
            .is_some_and(|allocator| allocator.register_sub_zone(start, limit))
    }

    fn classic_allocator(&self) -> &SharedClassicHeapAllocator {
        self.classic_allocator
            .as_ref()
            .expect("classic Memory Manager operation requires an attached bus")
    }

    fn classic_heap_ceiling(&self) -> u32 {
        self.classic_heap_limit
            .expect("classic Memory Manager operation requires an attached bus")
    }

    pub(crate) fn classic_heap_bump_ptr(&self) -> u32 {
        self.classic_allocator().heap_bump_ptr()
    }

    /// Conservative contiguous space for a new handle and its master pointer.
    /// Use the suffix beyond reserved ranges: the allocator can always bump
    /// both blocks there even when its free lists are fragmented.
    pub(crate) fn classic_new_handle_capacity(&self, stack_pointer: u32) -> u32 {
        let state = self.classic_allocator().0.borrow();
        let process_ceiling = self.classic_heap_ceiling();
        // Keep space below the live 68K stack for nested guest calls. The
        // classic allocator's synthetic ceiling can otherwise include it.
        let stack_ceiling = stack_pointer.saturating_sub(64 * 1024) & !3;
        let ceiling = if stack_pointer > state.heap_ptr {
            process_ceiling.min(stack_ceiling)
        } else {
            process_ceiling
        };
        let start = state.reserved_heap_ranges.iter().fold(state.heap_ptr, |cursor, &(start, end)| {
            if start < ceiling { cursor.max(end) } else { cursor }
        });
        let bump_capacity = ceiling.saturating_sub(start).saturating_sub(8) & !3;
        let master_ceiling = if stack_pointer > state.heap_ptr {
            process_ceiling.min(stack_pointer.saturating_sub(4096))
        } else {
            process_ceiling
        };
        let available_master = state.free_blocks.get(&4).is_some_and(|blocks| {
            blocks.iter().any(|&address| address.saturating_add(4) < master_ceiling
                && !SharedClassicHeapAllocator::range_overlaps_reserved(&state, address, 4))
        }) || state
            .free_master_pointers
            .first()
            .is_some_and(|&address| address.saturating_add(4) < master_ceiling)
            || ceiling.saturating_sub(start) > 4;
        let mut reusable = 0;
        if available_master {
            for (&size, blocks) in &state.free_blocks {
                for &address in blocks {
                    let candidate = size.min(ceiling.saturating_sub(address).saturating_sub(4)) & !3;
                    if candidate > 4
                        && SharedClassicHeapAllocator::can_reuse_bucket_for_request(size, candidate)
                        && !SharedClassicHeapAllocator::range_overlaps_reserved(&state, address, size)
                    {
                        reusable = reusable.max(candidate);
                    }
                }
            }
        }
        bump_capacity.max(reusable)
    }

    pub(crate) fn reserve_classic_heap(&mut self, size: u32) {
        self.classic_allocator()
            .reserve_until(0x20_0000 + ((size + 3) & !3));
    }

    pub(crate) fn reserve_classic_heap_range(&mut self, start_addr: u32, end_addr: u32) {
        self.classic_allocator().reserve_range(start_addr, end_addr);
    }

    pub(crate) fn classic_allocation_size(&self, address: u32) -> Option<u32> {
        self.classic_allocator().allocation_size(address)
    }

    /// Allocate a classic nonrelocatable block for this process.
    ///
    /// `NewPtr` returns a fixed block in the current heap or `NIL` with
    /// `memFullErr`. Inside Macintosh: Memory (1992), pp. 2-36--2-37.
    pub(crate) fn new_classic_ptr(&mut self, bus: &mut MacMemoryBus, size: u32) -> u32 {
        self.new_classic_ptr_below(bus, size, self.classic_heap_ceiling())
    }

    /// Allocate a classic pointer below an ABI-owned upper bound.
    ///
    /// A 68K Memory Manager trap supplies the active stack pointer here so a
    /// large fixed allocation cannot consume live stack frames. Native callers
    /// without a 68K stack retain the process heap ceiling.
    pub(crate) fn new_classic_ptr_below(
        &mut self,
        bus: &mut MacMemoryBus,
        size: u32,
        upper_bound: u32,
    ) -> u32 {
        self.assert_classic_memory_bus_attached(bus);
        let process_ceiling = self.classic_heap_ceiling();
        let heap_floor = self.classic_allocator().heap_bump_ptr();
        let effective_ceiling = if upper_bound > heap_floor && upper_bound < process_ceiling {
            upper_bound
        } else {
            process_ceiling
        };
        self.place_classic_block(bus, size, effective_ceiling, None)
    }

    /// Release a native or classic nonrelocatable block owned by this process.
    ///
    /// Native allocator metadata is updated immediately even when `DisposePtr`
    /// originates in an attached 68K callback. Inside Macintosh: Memory
    /// (1992), pp. 2-38--2-39.
    pub(crate) fn dispose_process_ptr(
        &mut self,
        bus: &mut MacMemoryBus,
        ptr: u32,
    ) -> Option<ProcessPtrRecord> {
        self.assert_classic_memory_bus_attached(bus);
        if self
            .native_allocator
            .as_ref()
            .is_some_and(|allocator| allocator.ptrs.iter().any(|record| record.ptr == ptr))
        {
            self.dispose_native_ptr(ptr)
        } else {
            self.classic_allocator().free(ptr);
            None
        }
    }

    /// Run one ordinary `NewHandle` request through the process Memory
    /// Manager. ABI adapters only decode their calling convention and encode
    /// this result; allocation addresses remain backend-owned. Current and
    /// system heap requests intentionally share the classic allocator until a
    /// distinct system-zone backend is modelled. `TempNewHandle` is not routed
    /// here because its result-code pointer and temporary lifetime are a
    /// separate operation. Inside Macintosh: Memory (1992), pp. 2-29--2-32.
    pub(crate) fn new_handle(
        &mut self,
        request: ProcessNewHandleRequest,
        backend: ProcessNewHandleBackend<'_>,
    ) -> ProcessNewHandleResult {
        let heap = request.heap;
        let size = match u32::try_from(request.logical_size) {
            Ok(size) => size,
            Err(_) => {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return ProcessNewHandleResult::failure(Self::MEM_FULL_ERR);
            }
        };

        let result = match backend {
            ProcessNewHandleBackend::Classic(bus) => self
                .allocate_classic_handle(bus, size, request.clear, heap)
                .map(|record| ProcessNewHandleResult::success(record.handle, record.ptr))
                .unwrap_or_else(ProcessNewHandleResult::failure),
            ProcessNewHandleBackend::Native(memory) => {
                // The native backend currently uses one physical allocator
                // for both Macintosh heap policies, as the classic backend
                // does above.
                let handle = self.allocate_native_handle(memory, Some(size), request.clear);
                if handle == 0 {
                    let error = self
                        .native_heap_state()
                        .map(|heap| heap.last_mem_error)
                        .unwrap_or(Self::MEM_FULL_ERR);
                    ProcessNewHandleResult::failure(error)
                } else {
                    self.native_allocation(handle)
                        .map(|record| ProcessNewHandleResult::success(record.handle, record.ptr))
                        .unwrap_or_else(|| ProcessNewHandleResult::failure(Self::NIL_HANDLE_ERR))
                }
            }
        };

        // The native allocator carries the process-level `MemError` state;
        // the 68K edge additionally publishes this same result to low-memory
        // `MemErr`. Keeping the error in the neutral result makes both ABIs
        // observe one policy while preserving their distinct return ABI.
        self.set_native_mem_error(result.error);
        result
    }

    /// Allocate a classic relocatable block and stable master pointer.
    ///
    /// `NewHandle` creates an unlocked, unpurgeable block and returns `NIL`
    /// if either allocation fails. Inside Macintosh: Memory (1992),
    /// pp. 2-29--2-31.
    fn allocate_classic_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        size: u32,
        clear: bool,
        _heap: ProcessHandleHeap,
    ) -> Result<ProcessHandleRecord, i16> {
        self.assert_classic_memory_bus_attached(bus);
        let ceiling = self.classic_heap_ceiling();
        let ptr = self.place_classic_block(bus, size, ceiling, None);
        if ptr == 0 && size > 0 {
            return Err(Self::MEM_FULL_ERR);
        }
        let handle = self.place_classic_master_pointer(bus, ceiling);
        let allocator = self.classic_allocator();
        if handle == 0 {
            allocator.free(ptr);
            return Err(Self::MEM_FULL_ERR);
        }
        bus.write_long(handle, ptr);
        if clear && size > 0 {
            bus.fill_zeros(ptr, size);
        }
        let record = ProcessHandleRecord {
            handle,
            ptr,
            size,
            capacity: allocator
                .allocation_capacity(ptr)
                .unwrap_or_else(|| SharedClassicHeapAllocator::allocation_bucket_size(size)),
        };
        self.commit_new_handle_record(record, false);
        Ok(record)
    }

    /// Compatibility wrapper for process-owned callers that already have a
    /// classic bus. New ordinary `NewHandle` entry points use [`Self::new_handle`]
    /// so clear/heap policy and the semantic result are shared across ABIs.
    pub(crate) fn new_classic_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        size: u32,
    ) -> Result<(u32, u32), i16> {
        let Some(request) =
            ProcessNewHandleRequest::from_unsigned(size, false, ProcessHandleHeap::Current)
        else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let result = self.new_handle(request, ProcessNewHandleBackend::Classic(bus));
        if result.error == Self::NO_ERR {
            Ok((result.handle, result.data_ptr))
        } else {
            Err(result.error)
        }
    }

    /// Allocate a current-heap handle containing a copy of `bytes`.
    ///
    /// `PtrToHand` creates a new relocatable block in the current heap and
    /// copies the requested bytes into it. Inside Macintosh: Memory (1992),
    /// pp. 2-60--2-61.
    pub(crate) fn copy_bytes_to_new_classic_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        bytes: &[u8],
    ) -> Result<(u32, u32), i16> {
        self.assert_classic_memory_bus_attached(bus);
        let size = u32::try_from(bytes.len()).map_err(|_| Self::MEM_FULL_ERR)?;
        let (handle, ptr) = self.new_classic_handle(bus, size)?;
        bus.write_bytes(ptr, bytes);
        Ok((handle, ptr))
    }

    fn process_handle_bytes(&self, bus: &MacMemoryBus, handle: u32) -> Result<Vec<u8>, i16> {
        self.assert_classic_memory_bus_attached(bus);
        if handle == 0 {
            return Err(Self::NIL_HANDLE_ERR);
        }
        let ptr = bus.read_long(handle);
        if ptr == 0 {
            return Err(Self::NIL_HANDLE_ERR);
        }
        if let Some(record) = self.native_allocation(handle) {
            if record.ptr != ptr {
                return Err(Self::NIL_HANDLE_ERR);
            }
            return Ok(bus.read_bytes(ptr, record.size as usize));
        }
        if self.classic_allocator().allocation_size(handle) != Some(4) {
            return Err(Self::MEM_WZ_ERR);
        }
        let Some(size) = self.classic_allocator().allocation_size(ptr) else {
            return Err(Self::MEM_WZ_ERR);
        };
        Ok(bus.read_bytes(ptr, size as usize))
    }

    /// Copy a relocatable block into a new handle in the source heap zone.
    ///
    /// The copy is unlocked, unpurgeable, and not a resource. Inside
    /// Macintosh: Memory (1992), pp. 2-62--2-63.
    pub(crate) fn copy_process_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
    ) -> Result<(u32, u32), i16> {
        let bytes = self.process_handle_bytes(bus, handle)?;
        if self.native_allocation(handle).is_some() {
            let copy = bus
                .with_foreign_address_space(|memory| {
                    self.copy_bytes_to_new_native_handle(memory, &bytes)
                })
                .ok_or(Self::PARAM_ERR)?;
            if copy == 0 {
                return Err(self
                    .native_heap_state()
                    .map(|heap| heap.last_mem_error)
                    .unwrap_or(Self::MEM_FULL_ERR));
            }
            return Ok((copy, bus.read_long(copy)));
        }
        self.copy_bytes_to_new_classic_handle(bus, &bytes)
    }

    /// Replace a native or classic relocatable block with copied bytes.
    ///
    /// `PtrToXHand` preserves the stable handle while changing its logical
    /// size and contents. Inside Macintosh: Memory (1992), pp. 2-61--2-62.
    pub(crate) fn replace_process_handle_bytes(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        bytes: &[u8],
    ) -> i16 {
        self.assert_classic_memory_bus_attached(bus);
        if handle == 0 {
            return Self::NIL_HANDLE_ERR;
        }
        if let Some(record) = self.native_allocation(handle) {
            return self
                .replace_native_handle_bytes(bus, handle, record.ptr, bytes)
                .map_or_else(|error| error, |_| Self::NO_ERR);
        }
        if self.classic_allocator().allocation_size(handle) != Some(4) {
            return Self::MEM_WZ_ERR;
        }
        let Ok(size) = u32::try_from(bytes.len()) else {
            return Self::MEM_FULL_ERR;
        };
        let result = self.set_process_handle_size(bus, handle, size);
        if result != Self::NO_ERR {
            return result;
        }
        let ptr = bus.read_long(handle);
        bus.write_bytes(ptr, bytes);
        Self::NO_ERR
    }

    /// Append bytes to a native or classic relocatable block.
    ///
    /// `HandAndHand` and `PtrAndHand` leave their source unchanged while the
    /// destination handle remains stable. Inside Macintosh: Memory (1992),
    /// pp. 2-64--2-66.
    pub(crate) fn append_bytes_to_process_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        bytes: &[u8],
    ) -> i16 {
        let mut combined = match self.process_handle_bytes(bus, handle) {
            Ok(bytes) => bytes,
            Err(error) => return error,
        };
        if combined.len().checked_add(bytes.len()).is_none() {
            return Self::MEM_FULL_ERR;
        }
        combined.extend_from_slice(bytes);
        self.replace_process_handle_bytes(bus, handle, &combined)
    }

    /// Append one relocatable block to another without changing the source.
    /// Inside Macintosh: Memory (1992), pp. 2-64--2-65.
    pub(crate) fn append_process_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        source: u32,
        destination: u32,
    ) -> i16 {
        let source_bytes = match self.process_handle_bytes(bus, source) {
            Ok(bytes) => bytes,
            Err(error) => return error,
        };
        self.append_bytes_to_process_handle(bus, destination, &source_bytes)
    }

    /// Allocate a classic master pointer whose relocatable block is empty.
    ///
    /// `NewEmptyHandle` returns a handle containing `NIL`. Inside Macintosh:
    /// Memory (1992), pp. 2-33--2-34.
    pub(crate) fn new_empty_classic_handle(&mut self, bus: &mut MacMemoryBus) -> Result<u32, i16> {
        self.assert_classic_memory_bus_attached(bus);
        let handle = self.place_classic_master_pointer(bus, self.classic_heap_ceiling());
        if handle == 0 {
            return Err(Self::MEM_FULL_ERR);
        }
        bus.write_long(handle, 0);
        Ok(handle)
    }

    /// Release a classic relocatable block and its master pointer.
    ///
    /// The stale reverse entry is intentionally retained because disposed
    /// master-pointer contents are undefined and `RecoverHandle` scans those
    /// slots. Inside Macintosh: Memory (1992), pp. 2-34--2-35, and Inside
    /// Macintosh Volume V (1986), p. V-579.
    pub(crate) fn dispose_classic_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        dispose_data: bool,
    ) {
        self.assert_classic_memory_bus_attached(bus);
        if handle == 0 {
            return;
        }
        let ptr = bus.read_long(handle);
        // In 24-bit mode the master pointer's high byte holds handle flags.
        let ptr = if bus.addressing_32_bit() { ptr } else { ptr & 0x00ff_ffff };
        if dispose_data {
            self.classic_allocator().free(ptr);
        }
        self.classic_allocator().free(handle);
        self.handle_state_bits.remove(&handle);
        self.handle_high_locked.remove(&handle);
    }

    fn commit_dispose_native_handle(&mut self, index: usize, record: ProcessHandleRecord) {
        self.native_allocations.remove(index);
        if record.ptr != 0 {
            self.ptr_to_handle.remove(&record.ptr);
            self.native_handle_ptrs.remove(&record.ptr);
        }
        self.handle_state_bits.remove(&record.handle);
        self.handle_high_locked.remove(&record.handle);
        self.native_handles.remove(&record.handle);
        if let Some(allocator) = &mut self.native_allocator {
            // Relocatable and nonrelocatable blocks share one heap: the freed
            // data rejoins the merging free list so any later request can use
            // it, and only the master pointer waits for a later NewHandle.
            // Inside Macintosh: Memory (1992), pp. 1-18--1-20 and 2-34.
            if record.ptr != 0 {
                allocator.release_ptr_block(record.ptr, record.capacity);
            }
            allocator.free_handle_blocks.push(ProcessHandleRecord {
                handle: record.handle,
                ptr: 0,
                size: 0,
                capacity: 0,
            });
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
    }

    /// Release a native or classic relocatable block and its master pointer.
    ///
    /// A native block is returned to the native allocator even when disposal
    /// originates in an attached 68K callback. Classic resource callers may
    /// retain their separately owned data block while still releasing the
    /// handle. Inside Macintosh: Memory (1992), pp. 2-34--2-35.
    pub(crate) fn dispose_process_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        dispose_classic_data: bool,
    ) -> Result<Option<ProcessHandleRecord>, i16> {
        self.assert_classic_memory_bus_attached(bus);
        let Some((index, record)) = self
            .native_allocations
            .iter()
            .copied()
            .enumerate()
            .find(|(_, record)| record.handle == handle)
        else {
            self.dispose_classic_handle(bus, handle, dispose_classic_data);
            return Ok(None);
        };
        if bus.read_long(handle) != record.ptr
            || bus
                .write_foreign_bytes(handle, &0u32.to_be_bytes())
                .is_none()
        {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        }
        self.commit_dispose_native_handle(index, record);
        Ok(Some(record))
    }

    /// Return the logical size of a native or classic nonrelocatable block.
    /// Inside Macintosh: Memory (1992), pp. 2-41--2-42.
    pub(crate) fn process_ptr_size(&self, bus: &MacMemoryBus, ptr: u32) -> Option<u32> {
        self.assert_classic_memory_bus_attached(bus);
        self.native_allocator
            .as_ref()
            .and_then(|allocator| allocator.ptrs.iter().find(|record| record.ptr == ptr))
            .map(|record| record.size)
            .or_else(|| self.classic_allocator().allocation_size(ptr))
    }

    /// Change a native or classic nonrelocatable block's logical size without
    /// moving its pointer. Inside Macintosh: Memory (1992), pp. 2-42--2-43.
    pub(crate) fn set_process_ptr_size(
        &mut self,
        bus: &mut MacMemoryBus,
        ptr: u32,
        new_size: u32,
    ) -> i16 {
        let ceiling = self.classic_heap_ceiling();
        match self.set_process_ptr_size_below(bus, ptr, new_size, ceiling, &HashSet::new()) {
            Ok(_) => Self::NO_ERR,
            Err(error) => error,
        }
    }

    /// Change a nonrelocatable block's logical size, growing a classic block
    /// in place below `upper_bound` when needed. Relocatable blocks after it
    /// that are unlocked move elsewhere, as the Memory Manager moves them to
    /// make room, and their master pointers follow; blocks in `pinned` never
    /// move. Returns the handles whose blocks moved. Inside Macintosh:
    /// Memory (1992), pp. 1-18--1-20 and 2-42--2-43.
    pub(crate) fn set_process_ptr_size_below(
        &mut self,
        bus: &mut MacMemoryBus,
        ptr: u32,
        new_size: u32,
        upper_bound: u32,
        pinned: &HashSet<u32>,
    ) -> Result<Vec<ProcessHandleMove>, i16> {
        self.assert_classic_memory_bus_attached(bus);
        if ptr == 0 {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        }
        let native_index = self
            .native_allocator
            .as_ref()
            .and_then(|allocator| allocator.ptrs.iter().position(|record| record.ptr == ptr));
        let (old_size, capacity) = if let Some(index) = native_index {
            let old_size = self
                .native_allocator
                .as_ref()
                .and_then(|allocator| allocator.ptrs.get(index))
                .map(|record| record.size)
                .unwrap_or(0);
            (
                old_size,
                SharedClassicHeapAllocator::allocation_bucket_size(old_size),
            )
        } else {
            let allocator = self.classic_allocator();
            let Some(old_size) = allocator.allocation_size(ptr) else {
                self.set_native_mem_error(Self::MEM_WZ_ERR);
                return Err(Self::MEM_WZ_ERR);
            };
            (
                old_size,
                allocator
                    .allocation_capacity(ptr)
                    .expect("classic pointer retains its allocation capacity"),
            )
        };
        if SharedClassicHeapAllocator::allocation_bucket_size(new_size) > capacity {
            if native_index.is_some() {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Err(Self::MEM_FULL_ERR);
            }
            let moves = self.grow_classic_ptr_in_place(bus, ptr, new_size, upper_bound, pinned);
            return match moves {
                Some(moves) => {
                    self.set_native_mem_error(Self::NO_ERR);
                    Ok(moves)
                }
                None => {
                    self.set_native_mem_error(Self::MEM_FULL_ERR);
                    Err(Self::MEM_FULL_ERR)
                }
            };
        }
        if new_size < old_size {
            bus.fill_zeros(ptr.wrapping_add(new_size), old_size - new_size);
        }
        if let Some(index) = native_index {
            let allocator = self
                .native_allocator
                .as_mut()
                .expect("native pointer record retains its allocator");
            allocator.ptrs[index].size = new_size;
            self.native_allocator_dirty = true;
        } else {
            self.classic_allocator().set_allocation_size(ptr, new_size);
        }
        self.set_native_mem_error(Self::NO_ERR);
        Ok(Vec::new())
    }

    /// The handle whose data is `block`, if it is a live, unlocked classic
    /// handle the Memory Manager may move. The handle is the one tracked for
    /// `block`, or else the only master pointer in a master pointer block
    /// that points at it. A block more than one master pointer points at
    /// never moves. Inside Macintosh: Memory (1992), pp. 1-18--1-20.
    fn movable_classic_block_handle(
        &self,
        bus: &MacMemoryBus,
        block: u32,
        master_pointer_owners: &HashMap<u32, Option<u32>>,
    ) -> Option<u32> {
        if matches!(master_pointer_owners.get(&block), Some(None)) {
            return None;
        }
        [
            self.ptr_to_handle.get(&block),
            master_pointer_owners.get(&block).copied().flatten(),
        ]
        .into_iter()
        .flatten()
        .find(|&handle| self.classic_handle_is_movable(bus, handle, block))
    }

    /// Map each block a live master pointer in a master pointer block points
    /// at to that master pointer; `None` marks a block more than one points
    /// at.
    fn classic_master_pointer_owners(&self, bus: &MacMemoryBus) -> HashMap<u32, Option<u32>> {
        let mask = if bus.addressing_32_bit() {
            u32::MAX
        } else {
            0x00ff_ffff
        };
        let mut owners = HashMap::new();
        for slot in self.classic_allocator().live_master_pointers() {
            let block = bus.read_long(slot) & mask;
            if block == 0 {
                continue;
            }
            owners
                .entry(block)
                .and_modify(|owner| *owner = None)
                .or_insert(Some(slot));
        }
        owners
    }

    fn classic_handle_is_movable(&self, bus: &MacMemoryBus, handle: u32, block: u32) -> bool {
        let master = bus.read_long(handle);
        // In 24-bit mode the master pointer's high byte holds the handle's
        // flags, and an application may lock it by setting bit 7 directly.
        let (address, locked_in_master) = if bus.addressing_32_bit() {
            (master, false)
        } else {
            (master & 0x00ff_ffff, master & 0x8000_0000 != 0)
        };
        address == block
            && !locked_in_master
            && self.classic_allocator().allocation_size(handle) == Some(4)
            && self
                .handle_state_bits
                .get(&handle)
                .is_none_or(|state| state & 0x80 == 0)
            && self.handle_high_locked.get(&handle).is_none()
    }

    fn grow_classic_ptr_in_place(
        &mut self,
        bus: &mut MacMemoryBus,
        ptr: u32,
        new_size: u32,
        upper_bound: u32,
        pinned: &HashSet<u32>,
    ) -> Option<Vec<ProcessHandleMove>> {
        // A live stack above the block bounds both the growth and the new
        // homes of moved blocks, wherever the heap cursor is.
        let process_ceiling = self.classic_heap_ceiling();
        let ceiling = if upper_bound > ptr && upper_bound < process_ceiling {
            upper_bound
        } else {
            process_ceiling
        };
        let mut owners = HashMap::new();
        let block_moves = {
            let bus: &MacMemoryBus = bus;
            let master_pointer_owners = self.classic_master_pointer_owners(bus);
            self.classic_allocator()
                .grow_allocation_in_place(ptr, new_size, ceiling, |block| {
                    if pinned.contains(&block) {
                        return false;
                    }
                    let handle =
                        self.movable_classic_block_handle(bus, block, &master_pointer_owners);
                    if let Some(handle) = handle {
                        owners.insert(block, handle);
                    }
                    handle.is_some()
                })?
        };
        Some(self.apply_classic_block_moves(bus, block_moves, &owners))
    }

    /// Copy each moved relocatable block to its new address and point its
    /// master pointer in `owners` there, keeping a 24-bit master pointer's
    /// flag byte.
    fn apply_classic_block_moves(
        &mut self,
        bus: &mut MacMemoryBus,
        block_moves: Vec<ClassicBlockMove>,
        owners: &HashMap<u32, u32>,
    ) -> Vec<ProcessHandleMove> {
        let mut moves = Vec::with_capacity(block_moves.len());
        for block_move in block_moves {
            let bytes = bus.read_bytes(block_move.old_ptr, block_move.size as usize);
            bus.write_bytes(block_move.new_ptr, &bytes);
            let handle = owners[&block_move.old_ptr];
            if self.ptr_to_handle.get(&block_move.old_ptr) == Some(handle) {
                self.ptr_to_handle.remove(&block_move.old_ptr);
            }
            let master = bus.read_long(handle);
            let master = if bus.addressing_32_bit() {
                block_move.new_ptr
            } else {
                (master & 0xff00_0000) | block_move.new_ptr
            };
            bus.write_long(handle, master);
            self.ptr_to_handle.insert(block_move.new_ptr, handle);
            moves.push(ProcessHandleMove {
                handle,
                old_ptr: block_move.old_ptr,
                new_ptr: block_move.new_ptr,
            });
        }
        moves
    }

    /// NewPtr for the 68K trap in the current heap: like
    /// [`Self::new_classic_ptr_below`], but when no free block fits, the new
    /// block takes the place of the lowest unlocked relocatable block that
    /// is big enough, which moves up, instead of going on top of the heap.
    /// Blocks in `pinned` never move. Returns the pointer and the handles
    /// whose blocks moved. Inside Macintosh: Memory (1992), pp. 1-18--1-20
    /// and 2-36--2-37.
    pub(crate) fn new_classic_ptr_low_below(
        &mut self,
        bus: &mut MacMemoryBus,
        size: u32,
        upper_bound: u32,
        pinned: &HashSet<u32>,
    ) -> (u32, Vec<ProcessHandleMove>) {
        self.assert_classic_memory_bus_attached(bus);
        let in_sub_zone = self
            .classic_allocator()
            .sub_zone_at(bus.read_long(crate::memory::globals::addr::THE_ZONE))
            .is_some();
        let process_ceiling = self.classic_heap_ceiling();
        let heap_floor = self.classic_allocator().heap_bump_ptr();
        // A stack at or below the heap cursor leaves no room to move a block
        // up; neither does one outside the process heap, whose bound is
        // unknown.
        if !in_sub_zone && upper_bound > heap_floor && upper_bound <= process_ceiling {
            let ceiling = upper_bound;
            let mut owners = HashMap::new();
            let placed = {
                let bus: &MacMemoryBus = bus;
                // Only a heap without a suitable free block needs these.
                let mut master_pointer_owners = None;
                self.classic_allocator()
                    .place_nonrelocatable_low(size, ceiling, |block| {
                        if pinned.contains(&block) {
                            return false;
                        }
                        let master_pointer_owners = master_pointer_owners
                            .get_or_insert_with(|| self.classic_master_pointer_owners(bus));
                        let handle =
                            self.movable_classic_block_handle(bus, block, master_pointer_owners);
                        if let Some(handle) = handle {
                            owners.insert(block, handle);
                        }
                        handle.is_some()
                    })
            };
            if let Some((ptr, block_move)) = placed {
                let moves = self.apply_classic_block_moves(bus, vec![block_move], &owners);
                return (ptr, moves);
            }
        }
        (
            self.new_classic_ptr_below(bus, size, upper_bound),
            Vec::new(),
        )
    }

    /// Return the logical size of a native or classic relocatable block.
    /// Inside Macintosh: Memory (1992), pp. 2-39--2-40.
    pub(crate) fn process_handle_size(&self, bus: &MacMemoryBus, handle: u32) -> Option<u32> {
        self.assert_classic_memory_bus_attached(bus);
        self.native_allocations
            .iter()
            .find(|record| record.handle == handle)
            .map(|record| record.size)
            .or_else(|| {
                (handle != 0)
                    .then(|| bus.read_long(handle))
                    .and_then(|ptr| self.classic_allocator().allocation_size(ptr))
            })
    }

    /// Whether `[address, address + len)` lies inside the allocated part of
    /// the native heap.
    ///
    /// Toolbox records a native process builds for itself (window ports and
    /// their PixMaps) are carved from this heap without per-block records.
    /// Classic trap code running inside the process, such as a 68K definition
    /// procedure, still receives pointers into it. Inside Macintosh: Memory
    /// (1992), pp. 1-8--1-11.
    pub(crate) fn native_heap_contains(&self, address: u32, len: u32) -> bool {
        self.native_heap_state().is_some_and(|heap| {
            address >= heap.heap_base
                && address
                    .checked_add(len)
                    .is_some_and(|end| end <= heap.heap_cursor)
        })
    }

    /// Return a relocatable block's logical size from process-owned allocator
    /// metadata and its current master pointer.
    ///
    /// Native imports can therefore inspect classic allocations without an
    /// architecture-specific bus adapter. Inside Macintosh: Memory (1992),
    /// pp. 2-39--2-40.
    pub(crate) fn process_handle_size_from_master_pointer(
        &mut self,
        handle: u32,
        ptr: u32,
    ) -> Option<u32> {
        let size = if handle == 0 || ptr == 0 {
            None
        } else {
            self.native_allocations
                .iter()
                .find(|record| record.handle == handle && record.ptr == ptr)
                .map(|record| record.size)
                .or_else(|| {
                    self.classic_allocator.as_ref().and_then(|allocator| {
                        if allocator.allocation_size(handle) == Some(4) {
                            allocator.allocation_size(ptr)
                        } else {
                            None
                        }
                    })
                })
        };
        self.set_native_mem_error(if size.is_some() {
            Self::NO_ERR
        } else {
            Self::NIL_HANDLE_ERR
        });
        size
    }

    /// Change the logical size of a native or classic relocatable block.
    ///
    /// The handle remains stable while the Memory Manager may move its data
    /// block and update the master pointer. Inside Macintosh: Memory (1992),
    /// pp. 2-40--2-41.
    pub(crate) fn set_process_handle_size(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        new_size: u32,
    ) -> i16 {
        self.assert_classic_memory_bus_attached(bus);
        if handle == 0 {
            return Self::NIL_HANDLE_ERR;
        }

        if let Some(record) = self.native_allocation(handle) {
            let Ok(new_len) = usize::try_from(new_size) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            let copy_len = record.size.min(new_size) as usize;
            let mut bytes = vec![0; new_len];
            if copy_len > 0 {
                bytes[..copy_len].copy_from_slice(&bus.read_bytes(record.ptr, copy_len));
            }
            return self
                .replace_native_handle_bytes(bus, handle, record.ptr, &bytes)
                .map_or_else(|error| error, |_| Self::NO_ERR);
        }

        let old_ptr = bus.read_long(handle);
        let old_size = self
            .classic_allocator()
            .allocation_size(old_ptr)
            .unwrap_or(0);
        if old_size == new_size
            || (old_ptr != 0
                && SharedClassicHeapAllocator::allocation_bucket_size(new_size)
                    == SharedClassicHeapAllocator::allocation_bucket_size(old_size))
        {
            if new_size < old_size {
                bus.fill_zeros(old_ptr.wrapping_add(new_size), old_size - new_size);
            }
            self.classic_allocator()
                .set_allocation_size(old_ptr, new_size);
            return Self::NO_ERR;
        }

        let new_ptr =
            self.place_classic_block(bus, new_size, self.classic_heap_ceiling(), Some(handle));
        if new_ptr == 0 && new_size > 0 {
            return Self::MEM_FULL_ERR;
        }
        let copy_len = old_size.min(new_size) as usize;
        if copy_len > 0 {
            let bytes = bus.read_bytes(old_ptr, copy_len);
            bus.write_bytes(new_ptr, &bytes);
        }
        self.classic_allocator().free(old_ptr);
        bus.write_long(handle, new_ptr);
        self.ptr_to_handle.remove(&old_ptr);
        self.ptr_to_handle.insert(new_ptr, handle);
        Self::NO_ERR
    }

    /// Resize a Resource Manager handle through the allocator that owns it.
    ///
    /// Resource metadata remains the Resource Manager's responsibility, but
    /// moving the relocatable block, updating the stable master pointer, and
    /// changing the reverse pointer index form one process Memory Manager
    /// transaction. This is especially important when 68K code resizes a
    /// resource handle allocated by the native PowerPC heap. Inside
    /// Macintosh: Memory (1992), pp. 2-40--2-41, and More Macintosh Toolbox
    /// (1993), pp. 1-84--1-85.
    pub(crate) fn resize_process_resource_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        backing_ptr: u32,
        new_size: u32,
    ) -> Result<(u32, u32), i16> {
        self.assert_classic_memory_bus_attached(bus);
        if handle == 0 {
            return Err(Self::NIL_HANDLE_ERR);
        }

        if let Some(record) = self.native_allocation(handle) {
            if record.ptr == 0 {
                if new_size == 0 {
                    self.set_native_mem_error(Self::NO_ERR);
                    return Ok((0, 0));
                }
                let Ok(len) = usize::try_from(new_size) else {
                    self.set_native_mem_error(Self::MEM_FULL_ERR);
                    return Err(Self::MEM_FULL_ERR);
                };
                return self.replace_native_handle_bytes_with_relocation(
                    bus,
                    handle,
                    0,
                    &vec![0; len],
                    true,
                );
            }
            if backing_ptr != 0 && backing_ptr != record.ptr {
                self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                return Err(Self::NIL_HANDLE_ERR);
            }
            let old_ptr = record.ptr;
            let result = self.set_process_handle_size(bus, handle, new_size);
            if result != Self::NO_ERR {
                return Err(result);
            }
            let new_ptr = self
                .native_allocation(handle)
                .map(|record| record.ptr)
                .ok_or(Self::NIL_HANDLE_ERR)?;
            return Ok((old_ptr, new_ptr));
        }

        if self.classic_allocator().allocation_size(handle) != Some(4) {
            return Err(Self::MEM_WZ_ERR);
        }
        let live_ptr = bus.read_long(handle);
        let old_ptr = if live_ptr != 0 { live_ptr } else { backing_ptr };
        if old_ptr == 0 && new_size == 0 {
            return Ok((0, 0));
        }
        let old_size = self
            .classic_allocator()
            .allocation_size(old_ptr)
            .unwrap_or(0);
        let old_capacity = SharedClassicHeapAllocator::allocation_bucket_size(old_size);
        let new_capacity = SharedClassicHeapAllocator::allocation_bucket_size(new_size);
        if old_ptr != 0 && new_capacity <= old_capacity {
            if new_size < old_size {
                bus.fill_zeros(old_ptr.wrapping_add(new_size), old_size - new_size);
            }
            self.classic_allocator()
                .set_allocation_size(old_ptr, new_size);
            return Ok((old_ptr, old_ptr));
        }

        let new_ptr =
            self.place_classic_block(bus, new_size, self.classic_heap_ceiling(), Some(handle));
        if new_ptr == 0 && new_size > 0 {
            return Err(Self::MEM_FULL_ERR);
        }
        let copy_len = old_size.min(new_size) as usize;
        if copy_len > 0 {
            let bytes = bus.read_bytes(old_ptr, copy_len);
            bus.write_bytes(new_ptr, &bytes);
        }
        self.classic_allocator().free(old_ptr);
        bus.write_long(handle, new_ptr);
        if old_ptr != 0 {
            self.ptr_to_handle.remove(&old_ptr);
        }
        if new_ptr != 0 {
            self.ptr_to_handle.insert(new_ptr, handle);
        }
        Ok((old_ptr, new_ptr))
    }

    /// Replace a native or classic relocatable block without changing its handle.
    ///
    /// The replacement has undefined contents and is left unlocked and
    /// unpurgeable. If allocation fails, the prior block, master pointer, and
    /// handle state remain unchanged. Inside Macintosh: Memory (1992),
    /// pp. 2-52--2-53.
    pub(crate) fn reallocate_process_handle(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        size: u32,
    ) -> Result<(u32, u32), i16> {
        self.assert_classic_memory_bus_attached(bus);
        if (size as i32) < 0 {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        }

        let native_record = self.native_allocation(handle);
        if native_record.is_none()
            && (handle == 0 || self.classic_allocator().allocation_size(handle) != Some(4))
        {
            return Err(Self::MEM_WZ_ERR);
        }

        let relocated = if let Some(record) = native_record {
            let Some(required) = ProcessNativeMemoryManager::native_allocation_size(size) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Err(Self::MEM_FULL_ERR);
            };
            let Some(allocator) = self.native_allocator.as_ref() else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Err(Self::MEM_FULL_ERR);
            };
            let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);
            let reusable = allocator.free_ptr_blocks.iter().any(|free| {
                free.ptr != record.ptr
                    && ProcessNativeMemoryManager::native_allocation_size(free.size)
                        .is_some_and(|capacity| {
                            capacity >= required
                                && free
                                    .ptr
                                    .checked_add(capacity)
                                    .is_some_and(|end| end <= allocation_limit)
                        })
            });
            if !reusable
                && ProcessNativeMemoryManager::native_allocation_bounds(
                    allocator.heap.heap_cursor,
                    allocation_limit,
                    required,
                    |ptr, len| bus.foreign_readonly_allocation_overlap_end(ptr, len),
                )
                .is_none()
            {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Err(Self::MEM_FULL_ERR);
            }
            let replacement = usize::try_from(size)
                .ok()
                .map(|len| vec![0xA5; len])
                .ok_or(Self::MEM_FULL_ERR)?;
            self.replace_native_handle_bytes_with_relocation(
                bus,
                handle,
                record.ptr,
                &replacement,
                true,
            )?
        } else {
            let new_ptr =
                self.place_classic_block(bus, size, self.classic_heap_ceiling(), Some(handle));
            if new_ptr == 0 && size > 0 {
                return Err(Self::MEM_FULL_ERR);
            }
            bus.fill_bytes(new_ptr, size, 0xA5);
            let old_ptr = bus.read_long(handle);
            self.classic_allocator().free(old_ptr);
            bus.write_long(handle, new_ptr);
            self.ptr_to_handle.remove(&old_ptr);
            self.ptr_to_handle.insert(new_ptr, handle);
            (old_ptr, new_ptr)
        };

        self.handle_state_bits.update(handle, |state| {
            let state = state.unwrap_or(0) & !0xC0;
            (state != 0).then_some(state)
        });
        self.handle_high_locked.remove(&handle);
        Ok(relocated)
    }

    /// Empty a native or classic relocatable block through the attached 68K bus.
    ///
    /// Allocation ownership and the reverse master-pointer index change as one
    /// process transaction while the stable handle and its resource/purge bits
    /// remain live. Inside Macintosh: Memory (1992), pp. 2-51--2-52.
    pub(crate) fn empty_process_handle(&mut self, bus: &mut MacMemoryBus, handle: u32) -> i16 {
        self.assert_classic_memory_bus_attached(bus);
        if let Some(record) = self.native_allocation(handle) {
            if self.state_for_handle(handle).unwrap_or(0) & 0x80 != 0 {
                self.set_native_mem_error(Self::MEM_PUR_ERR);
                return Self::MEM_PUR_ERR;
            }
            if bus.read_long(handle) != record.ptr
                || bus
                    .write_foreign_bytes(handle, &0u32.to_be_bytes())
                    .is_none()
            {
                self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                return Self::NIL_HANDLE_ERR;
            }
            self.commit_empty_native_handle(record);
            return Self::NO_ERR;
        }

        if handle == 0 || self.classic_allocator().allocation_size(handle) != Some(4) {
            return Self::MEM_WZ_ERR;
        }
        if self.state_for_handle(handle).unwrap_or(0) & 0x80 != 0 {
            return Self::MEM_PUR_ERR;
        }
        let ptr = bus.read_long(handle);
        if ptr != 0 {
            self.classic_allocator().free(ptr);
            self.ptr_to_handle.remove(&ptr);
        }
        bus.write_long(handle, 0);
        Self::NO_ERR
    }
}

impl ProcessNativeMemoryManager {
    #[cfg(test)]
    pub(crate) fn register_native_handle_records(
        &mut self,
        handles: impl IntoIterator<Item = (ProcessHandleRecord, u8)>,
    ) {
        self.replace_native_handle_records(handles);
    }

    #[cfg(test)]
    fn replace_native_handle_records(
        &mut self,
        handles: impl IntoIterator<Item = (ProcessHandleRecord, u8)>,
    ) {
        for ptr in self.native_handle_ptrs.drain() {
            self.ptr_to_handle.remove(&ptr);
        }
        for handle in self.native_handles.drain() {
            self.handle_state_bits.remove(&handle);
            self.handle_high_locked.remove(&handle);
        }
        self.native_allocations.clear();
        for (record, adapter_state) in handles {
            let ProcessHandleRecord { handle, ptr, .. } = record;
            if handle != 0 {
                if ptr != 0 {
                    self.ptr_to_handle.insert(ptr, handle);
                    self.native_handle_ptrs.insert(ptr);
                }
                self.handle_state_bits.insert(handle, adapter_state);
                self.native_handles.insert(handle);
                self.native_allocations.push(record);
            }
        }
    }

    pub(crate) fn state_for_handle(&self, handle: u32) -> Option<u8> {
        self.handle_state_bits
            .get(&handle)
            .or_else(|| self.native_handles.contains(&handle).then_some(0))
    }

    pub(crate) fn set_state_for_handle(&mut self, handle: u32, state: u8) {
        if handle != 0 {
            self.handle_state_bits.insert(handle, state);
            if state & 0x80 == 0 {
                self.handle_high_locked.remove(&handle);
            }
        }
    }

    /// Lock a relocatable block, optionally requesting high-heap placement.
    ///
    /// The master pointer remains stable; `HLockHi` records its placement
    /// request separately from the guest-visible state byte. Inside Macintosh:
    /// Memory (1992), pp. 2-46--2-49 and 2-58--2-59.
    pub(crate) fn lock_process_handle(&mut self, handle: u32, high: bool) {
        if handle == 0 {
            return;
        }
        let state = self.state_for_handle(handle).unwrap_or(0) | 0x80;
        self.set_state_for_handle(handle, state);
        if high {
            self.handle_high_locked.insert(handle, true);
        }
    }

    /// Unlock a relocatable block and clear any high-heap placement request.
    /// Inside Macintosh: Memory (1992), pp. 2-46--2-49.
    pub(crate) fn unlock_process_handle(&mut self, handle: u32) {
        if handle == 0 {
            return;
        }
        let state = self.state_for_handle(handle).unwrap_or(0) & !0x80;
        self.set_state_for_handle(handle, state);
    }

    /// Change whether a relocatable block may be purged while preserving its
    /// lock and resource properties. Inside Macintosh: Memory (1992),
    /// pp. 2-46--2-48.
    pub(crate) fn set_process_handle_purgeable(&mut self, handle: u32, purgeable: bool) {
        if handle == 0 {
            return;
        }
        let state = self.state_for_handle(handle).unwrap_or(0);
        let state = if purgeable {
            state | 0x40
        } else {
            state & !0x40
        };
        self.set_state_for_handle(handle, state);
    }

    /// Restore the lock and purge properties of a relocatable block without
    /// changing its resource bit. Inside Macintosh: Memory (1992), p. 2-49.
    pub(crate) fn restore_process_handle_state(&mut self, handle: u32, state: u8) {
        if handle == 0 {
            return;
        }
        let resource = self.state_for_handle(handle).unwrap_or(0) & 0x20;
        self.set_state_for_handle(handle, resource | (state & 0xC0));
    }

    /// Change the resource property of a relocatable block while preserving
    /// its lock and purge properties. Inside Macintosh: Memory (1992),
    /// pp. 2-49--2-51.
    pub(crate) fn set_process_handle_resource(&mut self, handle: u32, resource: bool) {
        if handle == 0 {
            return;
        }
        let state = self.state_for_handle(handle).unwrap_or(0);
        let state = if resource {
            state | 0x20
        } else {
            state & !0x20
        };
        self.set_state_for_handle(handle, state);
    }

    pub(crate) fn native_handle_state(&self, handle: u32) -> ProcessHandleStateRecord {
        let bits = self.state_for_handle(handle).unwrap_or(0x40);
        let locked = bits & 0x80 != 0;
        ProcessHandleStateRecord {
            handle,
            locked,
            high_locked: locked && self.handle_high_locked.get(&handle).unwrap_or(false),
            no_purge: bits & 0x40 == 0,
            resource: bits & 0x20 != 0,
        }
    }

    #[cfg(test)]
    pub(crate) fn set_native_handle_state(&mut self, state: ProcessHandleStateRecord) {
        let mut bits = 0u8;
        if state.locked {
            bits |= 0x80;
        }
        if !state.no_purge {
            bits |= 0x40;
        }
        if state.resource {
            bits |= 0x20;
        }
        self.set_state_for_handle(state.handle, bits);
        if state.locked && state.high_locked {
            self.handle_high_locked.insert(state.handle, true);
        }
    }

    pub(crate) fn native_allocation(&self, handle: u32) -> Option<ProcessHandleRecord> {
        self.native_allocations
            .iter()
            .find(|record| record.handle == handle)
            .copied()
    }

    pub(crate) fn native_handle_records(&self) -> &[ProcessHandleRecord] {
        &self.native_allocations
    }

    fn set_native_allocation_record(&mut self, record: ProcessHandleRecord) {
        if let Some(existing) = self
            .native_allocations
            .iter_mut()
            .find(|existing| existing.handle == record.handle)
        {
            *existing = record;
        } else {
            self.native_allocations.push(record);
        }
    }

    /// Commit the process-visible part of a successful ordinary handle
    /// allocation. Physical allocator bookkeeping stays in the selected
    /// backend, but the master-pointer reverse index and initial handle state
    /// are one process-level authority for both classic and native handles.
    fn commit_new_handle_record(&mut self, record: ProcessHandleRecord, native: bool) {
        if record.handle == 0 {
            return;
        }
        if record.ptr != 0 {
            self.ptr_to_handle.insert(record.ptr, record.handle);
        }
        self.handle_state_bits
            .insert(record.handle, ProcessNewHandleResult::INITIAL_STATE_BITS);
        if native {
            self.set_native_allocation_record(record);
            if record.ptr != 0 {
                self.native_handle_ptrs.insert(record.ptr);
            }
            self.native_handles.insert(record.handle);
        }
    }

    fn native_allocation_size(size: u32) -> Option<u32> {
        Some(
            size.checked_add(Self::NATIVE_HEAP_ALIGNMENT - 1)? & !(Self::NATIVE_HEAP_ALIGNMENT - 1),
        )
        .map(|size| size.max(Self::NATIVE_HEAP_ALIGNMENT))
    }

    fn native_allocation_bounds(
        heap_cursor: u32,
        heap_limit: u32,
        aligned_size: u32,
        mut readonly_overlap_end: impl FnMut(u32, u32) -> Option<u32>,
    ) -> Option<(u32, u32)> {
        let mut ptr = heap_cursor.checked_add(Self::NATIVE_HEAP_ALIGNMENT - 1)?
            & !(Self::NATIVE_HEAP_ALIGNMENT - 1);
        loop {
            let next = ptr.checked_add(aligned_size)?;
            if next >= heap_limit {
                return None;
            }
            let Some(reserved_end) = readonly_overlap_end(ptr, aligned_size) else {
                return Some((ptr, next));
            };
            ptr = reserved_end.checked_add(Self::NATIVE_HEAP_ALIGNMENT - 1)?
                & !(Self::NATIVE_HEAP_ALIGNMENT - 1);
        }
    }

    pub(crate) fn set_native_mem_error(&mut self, error: i16) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.last_mem_error = error;
            self.native_allocator_dirty = true;
        }
    }

    /// Increase the native address ceiling after the caller has excluded fixed
    /// stack, device, and system mappings from application allocations.
    pub(crate) fn grow_native_heap_limit(&mut self, heap_limit: u32) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.heap_limit = allocator.heap.heap_limit.max(heap_limit);
            self.native_allocator_dirty = true;
        }
    }

    /// Set the expandable application-heap boundary for subsequent native
    /// allocations. The caller has already enforced the guest stack ceiling.
    #[cfg(test)]
    pub(crate) fn set_native_heap_limit(&mut self, heap_limit: u32) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.heap_limit = heap_limit;
            self.native_allocator_dirty = true;
        }
    }

    /// Return the process-owned application heap limit used by native Memory
    /// Manager imports. A caller-provided fallback keeps standalone managers
    /// useful before a native application partition has been initialized.
    pub(crate) fn application_heap_limit(&self, fallback: u32) -> u32 {
        self.application_heap_limit.unwrap_or(fallback)
    }

    pub(crate) fn application_heap_limit_is_set(&self) -> bool {
        self.application_heap_limit.is_some()
    }

    /// Return the effective native allocation boundary for the current
    /// process. The native heap's limit describes the mapped address ceiling;
    /// `ApplLimit` is the guest-visible boundary within that mapping. Native
    /// Memory Manager allocations must honor both. Inside Macintosh: Memory
    /// (1992), pp. 2-42--2-44 and 2-83--2-85.
    pub(crate) fn native_allocation_limit(&self, native_heap_limit: u32) -> u32 {
        self.application_heap_limit(native_heap_limit)
            .min(native_heap_limit)
    }

    /// Set the process-owned application heap limit without changing the
    /// native allocator's physical ceiling. Inside Macintosh: Memory (1992),
    /// pp. 2-83--2-85.
    pub(crate) fn set_application_heap_limit(&mut self, heap_limit: u32) {
        self.application_heap_limit = Some(heap_limit);
    }

    /// Record that the process application heap has been expanded to its limit.
    ///
    /// `MaxApplZone` grows the application heap as far as possible. Inside
    /// Macintosh: Memory (1992), pp. 2-83--2-84.
    pub(crate) fn maximize_native_heap(&mut self) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.heap_maximized = true;
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
    }

    /// Record one process-level request for another block of master pointers.
    ///
    /// `MoreMasters` adds master pointers to the current heap zone. Inside
    /// Macintosh: Memory (1992), pp. 2-85--2-86.
    pub(crate) fn request_native_master_pointers(&mut self) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.master_pointer_blocks_requested = allocator
                .heap
                .master_pointer_blocks_requested
                .saturating_add(1);
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
    }

    fn prepare_native_allocation(
        memory: &mut GuestAddressSpace,
        ptr: u32,
        required: u32,
        clear: bool,
    ) -> bool {
        // Probe and clear a chunk at a time rather than a byte at a time,
        // matching `preflight_writable_range` between them.
        const CHUNK: u32 = 4096;
        let mut scratch = vec![0u8; required.min(CHUNK) as usize];
        let mut fully_mapped = true;
        let mut offset = 0;
        while offset < required {
            let len = (required - offset).min(CHUNK) as usize;
            let mapped = ptr
                .checked_add(offset)
                .is_some_and(|address| memory.read_bytes_into(address, &mut scratch[..len]).is_some());
            if !mapped {
                fully_mapped = false;
                break;
            }
            offset += len as u32;
        }
        if !fully_mapped {
            let Ok(required) = usize::try_from(required) else {
                return false;
            };
            memory.add_region(ptr, vec![0; required]);
            return true;
        }
        if !memory.preflight_writable_range(ptr, required) {
            return false;
        }
        if clear {
            // The probe left the guest's own bytes here.
            scratch.fill(0);
            let mut offset = 0;
            while offset < required {
                let len = (required - offset).min(CHUNK) as usize;
                memory
                    .write_bytes(ptr + offset, &scratch[..len])
                    .expect("preflighted native allocation remains writable");
                offset += len as u32;
            }
        }
        true
    }

    /// Reserve process-owned native heap bytes for Toolbox records that are
    /// not exposed as caller-disposable pointers.
    pub(crate) fn reserve_native_bytes(
        &mut self,
        memory: &mut GuestAddressSpace,
        size: u32,
        clear: bool,
    ) -> u32 {
        let Some(required) = Self::native_allocation_size(size) else {
            return 0;
        };
        let Some(heap) = self.native_heap_state() else {
            return 0;
        };
        let allocation_limit = self.native_allocation_limit(heap.heap_limit);
        let Some((ptr, next)) = Self::native_allocation_bounds(
            heap.heap_cursor,
            allocation_limit,
            required,
            |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
        ) else {
            return 0;
        };
        if !Self::prepare_native_allocation(memory, ptr, required, clear) {
            return 0;
        }
        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        allocator.heap.heap_cursor = next;
        self.native_allocator_dirty = true;
        ptr
    }

    /// Validate the CFM cursor before publishing its prepared memory layout.
    /// The synchronous commit must not reenter the allocator and must preserve
    /// external state on failure. No guest code may execute inside it.
    pub(crate) fn commit_native_heap_cursor_with(
        &mut self,
        expected_cursor: u32,
        heap_cursor: u32,
        commit: impl FnOnce() -> bool,
    ) -> bool {
        let Some(allocator) = self.native_allocator.as_mut() else {
            return false;
        };
        if expected_cursor != allocator.heap.heap_cursor
            || heap_cursor < expected_cursor
            || heap_cursor >= allocator.heap.heap_limit
        {
            return false;
        }
        if !commit() {
            return false;
        }
        allocator.heap.heap_cursor = heap_cursor;
        self.native_allocator_dirty = true;
        true
    }

    /// Allocate a native nonrelocatable block in the process heap.
    ///
    /// `NewPtr` reserves fixed storage and `DisposePtr` returns it to the
    /// application heap. Inside Macintosh: Memory (1992), pp. 2-42--2-44.
    pub(crate) fn new_native_ptr(
        &mut self,
        memory: &mut GuestAddressSpace,
        size: u32,
        clear: bool,
    ) -> u32 {
        let Some(required) = Self::native_allocation_size(size) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };
        let Some(allocator) = self.native_allocator.as_ref() else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };
        let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);
        let reusable_index = allocator
            .free_ptr_blocks
            .iter()
            .enumerate()
            .filter_map(|(index, record)| {
                let capacity = Self::native_allocation_size(record.size)?;
                (capacity >= required
                    && record
                        .ptr
                        .checked_add(capacity)
                        .is_some_and(|end| end <= allocation_limit))
                .then_some((index, capacity))
            })
            .min_by_key(|(_, capacity)| *capacity)
            .map(|(index, _)| index);
        let allocation = if let Some(index) = reusable_index {
            Some((allocator.free_ptr_blocks[index].ptr, None))
        } else {
            Self::native_allocation_bounds(
                allocator.heap.heap_cursor,
                allocation_limit,
                required,
                |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
            )
            .map(|(ptr, next)| (ptr, Some(next)))
        };
        let Some((ptr, next_cursor)) = allocation else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };

        if !Self::prepare_native_allocation(memory, ptr, required, clear) {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        }

        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        if let Some(index) = reusable_index {
            allocator.take_ptr_block(index, required);
        }
        if let Some(next_cursor) = next_cursor {
            allocator.heap.heap_cursor = next_cursor;
        }
        allocator.ptrs.push(ProcessPtrRecord { ptr, size });
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.native_allocator_dirty = true;
        ptr
    }

    pub(crate) fn dispose_native_ptr(&mut self, ptr: u32) -> Option<ProcessPtrRecord> {
        let mut disposed = None;
        if let Some(allocator) = &mut self.native_allocator {
            if let Some(index) = allocator.ptrs.iter().position(|record| record.ptr == ptr) {
                let record = allocator.ptrs.remove(index);
                allocator.release_ptr_block(record.ptr, record.size);
                disposed = Some(record);
            }
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
        disposed
    }

    /// Remember that the fragment behind the RoutineDescriptor record at
    /// `record` could not be prepared. Each allocator keeps the note until it
    /// releases the block the record lies in, so another definition loaded at
    /// the same address starts afresh.
    pub(crate) fn note_unprepared_fragment(&mut self, record: u32) {
        if let Some(allocator) = &mut self.native_allocator {
            allocator.unprepared_fragments.insert(record);
        }
        if let Some(allocator) = &self.classic_allocator {
            allocator.0.borrow_mut().unprepared_fragments.insert(record);
        }
    }

    /// Whether `record` was noted and its block is still the same one: a
    /// release by either allocator removes that allocator's note.
    pub(crate) fn is_unprepared_fragment(&self, record: u32) -> bool {
        let native = self
            .native_allocator
            .as_ref()
            .map(|allocator| allocator.unprepared_fragments.contains(&record));
        let classic = self
            .classic_allocator
            .as_ref()
            .map(|allocator| allocator.0.borrow().unprepared_fragments.contains(&record));
        (native.is_some() || classic.is_some()) && native.unwrap_or(true) && classic.unwrap_or(true)
    }

    /// Allocate tracked implementation-owned scratch without changing MemErr.
    pub(crate) fn new_native_scratch(&mut self, memory: &mut GuestAddressSpace, size: u32) -> u32 {
        let error = self.native_heap_state().map(|heap| heap.last_mem_error);
        let ptr = self.new_native_ptr(memory, size, true);
        if let Some(error) = error {
            self.set_native_mem_error(error);
        }
        ptr
    }

    /// Release implementation-owned scratch without overwriting guest MemErr.
    pub(crate) fn release_native_scratch(&mut self, ptr: u32) {
        let error = self.native_heap_state().map(|heap| heap.last_mem_error);
        self.dispose_native_ptr(ptr);
        if let Some(error) = error {
            self.set_native_mem_error(error);
        }
    }

    /// Replace native fixed storage while preserving its existing bytes.
    ///
    /// StdCLib `realloc` may move a block, unlike the Memory Manager's
    /// in-place `SetPtrSize`. Keep the old allocation live until the new
    /// storage and byte copy both succeed so a failed replacement is atomic.
    pub(crate) fn reallocate_native_ptr(
        &mut self,
        memory: &mut GuestAddressSpace,
        ptr: u32,
        size: u32,
    ) -> u32 {
        if ptr == 0 {
            return self.new_native_ptr(memory, size, false);
        }
        let Some(record) = self.native_allocator.as_ref().and_then(|allocator| {
            allocator
                .ptrs
                .iter()
                .find(|record| record.ptr == ptr)
                .copied()
        }) else {
            self.set_native_mem_error(Self::PARAM_ERR);
            return 0;
        };
        if size == 0 {
            let _ = self.dispose_native_ptr(ptr);
            return 0;
        }
        let copy_size = record.size.min(size);
        let Some(bytes) = (0..copy_size)
            .map(|offset| PpcMemory::read_u8(memory, ptr + offset))
            .collect::<Option<Vec<_>>>()
        else {
            self.set_native_mem_error(Self::PARAM_ERR);
            return 0;
        };

        let snapshot = self.detached_clone();
        let replacement = self.new_native_ptr(memory, size, false);
        if replacement == 0 {
            return 0;
        }
        if memory.write_bytes(replacement, &bytes).is_none() {
            self.restore_native_snapshot(snapshot);
            self.set_native_mem_error(Self::PARAM_ERR);
            return 0;
        }
        let _ = self.dispose_native_ptr(ptr);
        replacement
    }

    /// Reclaim a contiguous tail allocation from the native process heap.
    ///
    /// Composite Toolbox objects can own both fixed blocks and relocatable
    /// blocks allocated immediately before them. Once their guest-visible
    /// records are disposed, returning the whole contiguous tail prevents
    /// adapter-local cursor and free-list surgery. `DisposeGWorld` uses this
    /// for its pixel image, PixMap, port, and owned color table. Imaging With
    /// QuickDraw (1994), p. 6-25.
    pub(crate) fn reclaim_native_heap_tail(
        &mut self,
        reclaim_base: u32,
        disposed_ptrs: &[u32],
        disposed_handle: Option<u32>,
    ) -> bool {
        let Some(allocator) = self.native_allocator.as_ref() else {
            return false;
        };
        let allocation_crosses_base = |ptr: u32, size: u32| {
            ptr < reclaim_base
                && Self::native_allocation_size(size)
                    .and_then(|size| ptr.checked_add(size))
                    .is_some_and(|end| end > reclaim_base)
        };
        if reclaim_base < allocator.heap.heap_base
            || reclaim_base > allocator.heap.heap_cursor
            || disposed_ptrs
                .iter()
                .any(|ptr| !allocator.ptrs.iter().any(|record| record.ptr == *ptr))
            || allocator.ptrs.iter().any(|record| {
                (record.ptr >= reclaim_base && !disposed_ptrs.contains(&record.ptr))
                    || allocation_crosses_base(record.ptr, record.size)
            })
            || allocator
                .free_ptr_blocks
                .iter()
                .any(|record| allocation_crosses_base(record.ptr, record.size))
            || self.native_allocations.iter().any(|record| {
                record.handle >= reclaim_base
                    || record.ptr >= reclaim_base
                    || allocation_crosses_base(record.handle, 4)
                    || allocation_crosses_base(record.ptr, record.capacity)
            })
            || disposed_handle.is_some_and(|handle| {
                !allocator
                    .free_handle_blocks
                    .iter()
                    .any(|record| record.handle == handle)
            })
        {
            return false;
        }
        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        allocator
            .ptrs
            .retain(|record| !disposed_ptrs.contains(&record.ptr));
        allocator
            .free_ptr_blocks
            .retain(|record| record.ptr < reclaim_base);
        allocator.free_handle_blocks.retain_mut(|record| {
            if record.handle >= reclaim_base {
                false
            } else {
                if record.ptr >= reclaim_base {
                    record.ptr = 0;
                    record.size = 0;
                    record.capacity = 0;
                }
                true
            }
        });
        allocator.heap.heap_cursor = reclaim_base;
        // A block freed earlier may now end at the lowered cursor.
        while let Some(index) = allocator.free_ptr_blocks.iter().position(|free| {
            Self::native_allocation_size(free.size)
                .and_then(|capacity| free.ptr.checked_add(capacity))
                == Some(allocator.heap.heap_cursor)
        }) {
            let free = allocator.free_ptr_blocks.swap_remove(index);
            allocator.heap.heap_cursor = free.ptr;
        }
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.native_allocator_dirty = true;
        true
    }

    pub(crate) fn native_ptr_size(&mut self, ptr: u32) -> u32 {
        let size = self
            .native_allocator
            .as_ref()
            .and_then(|allocator| allocator.ptrs.iter().find(|record| record.ptr == ptr))
            .map_or(0, |record| record.size);
        self.set_native_mem_error(if size == 0 {
            Self::PARAM_ERR
        } else {
            Self::NO_ERR
        });
        size
    }

    /// Return a fixed block's logical size for a native import, including a
    /// classic block owned by an attached 68K Memory Manager. Native imports
    /// have no `MacMemoryBus` parameter, so this lookup deliberately consults
    /// only process-owned metadata. Inside Macintosh: Memory (1992),
    /// pp. 2-41--2-44.
    pub(crate) fn process_ptr_size_for_native_import(&mut self, ptr: u32) -> u32 {
        if let Some(size) = self.native_allocator.as_ref().and_then(|allocator| {
            allocator
                .ptrs
                .iter()
                .find(|record| record.ptr == ptr)
                .map(|record| record.size)
        }) {
            self.set_native_mem_error(if size == 0 {
                Self::PARAM_ERR
            } else {
                Self::NO_ERR
            });
            return size;
        }
        if let Some(size) = self
            .classic_allocator
            .as_ref()
            .and_then(|allocator| allocator.allocation_size(ptr))
        {
            self.set_native_mem_error(Self::NO_ERR);
            return size;
        }
        self.set_native_mem_error(Self::PARAM_ERR);
        0
    }

    fn copy_bytes_to_new_classic_handle_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        bytes: &[u8],
    ) -> Result<u32, i16> {
        let Ok(size) = u32::try_from(bytes.len()) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let allocator_before = allocator.0.borrow().clone();
        let ptr = allocator.allocate(size, 4, self.classic_heap_ceiling());
        if ptr == 0 && size > 0 {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        }
        let handle = allocator.allocate_master_pointer(self.classic_heap_ceiling());
        if handle == 0 {
            *allocator.0.borrow_mut() = allocator_before;
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        }

        if (size > 0 && !memory.preflight_writable_range(ptr, size))
            || !memory.preflight_writable_range(handle, 4)
        {
            *allocator.0.borrow_mut() = allocator_before;
            self.set_native_mem_error(Self::PARAM_ERR);
            return Err(Self::PARAM_ERR);
        }
        let mut data_before = vec![0; bytes.len()];
        let mut master_before = [0; 4];
        if (size > 0 && memory.read_bytes_into(ptr, &mut data_before).is_none())
            || memory
                .read_bytes_into(handle, &mut master_before)
                .is_none()
        {
            *allocator.0.borrow_mut() = allocator_before;
            self.set_native_mem_error(Self::PARAM_ERR);
            return Err(Self::PARAM_ERR);
        }
        if (size > 0 && memory.write_bytes(ptr, bytes).is_none())
            || memory.write_bytes(handle, &ptr.to_be_bytes()).is_none()
        {
            if size > 0 {
                let _ = memory.write_bytes(ptr, &data_before);
            }
            let _ = memory.write_bytes(handle, &master_before);
            *allocator.0.borrow_mut() = allocator_before;
            self.set_native_mem_error(Self::PARAM_ERR);
            return Err(Self::PARAM_ERR);
        }

        self.ptr_to_handle.insert(ptr, handle);
        self.set_state_for_handle(handle, 0);
        self.set_native_mem_error(Self::NO_ERR);
        Ok(handle)
    }

    /// Copy a native or classic relocatable block through the process address
    /// space used by native imports.
    ///
    /// The source is validated and read completely before allocating the new
    /// handle in the source allocator. The copy is unlocked, unpurgeable, and
    /// not a resource. Inside Macintosh: Memory (1992), pp. 2-62--2-64.
    pub(crate) fn copy_process_handle_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
    ) -> Result<u32, i16> {
        if handle == 0 {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        }

        let (ptr, size, capacity, source_is_native) =
            if let Some(record) = self.native_allocation(handle) {
                let Some(master_ptr) = PpcMemory::read_u32_be(memory, handle) else {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                };
                if master_ptr == 0 {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                }
                if master_ptr != record.ptr
                    || self.ptr_to_handle.get(&master_ptr) != Some(handle)
                    || record.size > record.capacity
                {
                    self.set_native_mem_error(Self::MEM_WZ_ERR);
                    return Err(Self::MEM_WZ_ERR);
                }
                (master_ptr, record.size, record.capacity, true)
            } else {
                let Some(allocator) = self.classic_allocator.clone() else {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                };
                if allocator.allocation_size(handle) != Some(4) {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                }
                let Some(master_ptr) = PpcMemory::read_u32_be(memory, handle) else {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                };
                if master_ptr == 0 {
                    self.set_native_mem_error(Self::NIL_HANDLE_ERR);
                    return Err(Self::NIL_HANDLE_ERR);
                }
                let Some(size) = allocator.allocation_size(master_ptr) else {
                    self.set_native_mem_error(Self::MEM_WZ_ERR);
                    return Err(Self::MEM_WZ_ERR);
                };
                let Some(capacity) = allocator.allocation_capacity(master_ptr) else {
                    self.set_native_mem_error(Self::MEM_WZ_ERR);
                    return Err(Self::MEM_WZ_ERR);
                };
                if self.ptr_to_handle.get(&master_ptr) != Some(handle)
                    || size > capacity
                    || master_ptr == handle
                    || handle.checked_add(4).is_some_and(|master_end| {
                        master_ptr < master_end
                            && handle < master_ptr.saturating_add(capacity)
                    })
                {
                    self.set_native_mem_error(Self::MEM_WZ_ERR);
                    return Err(Self::MEM_WZ_ERR);
                }
                (master_ptr, size, capacity, false)
            };

        let Ok(byte_count) = usize::try_from(size) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let mut bytes = vec![0; byte_count];
        if size > capacity || memory.read_bytes_into(ptr, &mut bytes).is_none() {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Err(Self::PARAM_ERR);
        }

        let copy = if source_is_native {
            let copy = self.copy_bytes_to_new_native_handle(memory, &bytes);
            if copy == 0 {
                return Err(self
                    .native_heap_state()
                    .map(|heap| heap.last_mem_error)
                    .unwrap_or(Self::MEM_FULL_ERR));
            }
            copy
        } else {
            self.copy_bytes_to_new_classic_handle_from_native_import(memory, &bytes)?
        };
        self.set_native_mem_error(Self::NO_ERR);
        Ok(copy)
    }

    /// Resize a native or classic fixed block from a native import without
    /// moving its guest address. Classic allocations retain their physical
    /// bucket capacity even when their logical size shrinks. Inside
    /// Macintosh: Memory (1992), pp. 2-42--2-44.
    pub(crate) fn set_process_ptr_size_for_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        ptr: u32,
        new_size: u32,
    ) -> i16 {
        if self
            .native_allocator
            .as_ref()
            .is_some_and(|allocator| allocator.ptrs.iter().any(|record| record.ptr == ptr))
        {
            return self.set_native_ptr_size(memory, ptr, new_size);
        }

        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        };
        let Some(old_size) = allocator.allocation_size(ptr) else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        };
        let capacity = allocator
            .allocation_capacity(ptr)
            .expect("classic pointer retains its allocation capacity");
        if SharedClassicHeapAllocator::allocation_bucket_size(new_size) > capacity {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }

        if new_size < old_size {
            let Some(tail) = ptr.checked_add(new_size) else {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            };
            let Ok(tail_len) = usize::try_from(old_size - new_size) else {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            };
            if memory.write_bytes(tail, &vec![0; tail_len]).is_none() {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
        }

        allocator.set_allocation_size(ptr, new_size);
        self.set_native_mem_error(Self::NO_ERR);
        Self::NO_ERR
    }

    /// Dispose a classic fixed block from a native import when the process
    /// manager owns the classic allocator. The guest bytes remain in the bus
    /// mapping; only the process-owned allocation metadata moves to its free
    /// list, matching `DisposePtr`'s classic semantics. Inside Macintosh:
    /// Memory (1992), pp. 2-38--2-39.
    pub(crate) fn dispose_classic_ptr_from_native_import(&mut self, ptr: u32) -> bool {
        let Some(allocator) = self.classic_allocator.as_ref() else {
            return false;
        };
        if allocator.allocation_size(ptr).is_none() {
            return false;
        }
        allocator.free(ptr);
        self.set_native_mem_error(Self::NO_ERR);
        true
    }

    /// Empty a native or classic relocatable block from a native import.
    ///
    /// The live master pointer is read and cleared through the process address
    /// space before allocator metadata is committed, so a failed guest write
    /// leaves the allocation intact. The stable master-pointer block and its
    /// state bits remain allocated. Inside Macintosh: Memory (1992),
    /// pp. 2-51--2-52.
    pub(crate) fn empty_process_handle_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
    ) -> i16 {
        if self.native_allocation(handle).is_some() {
            return self.empty_native_handle(memory, handle);
        }

        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if handle == 0 || allocator.allocation_size(handle) != Some(4) {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }
        if self.state_for_handle(handle).unwrap_or(0) & 0x20 != 0 {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }
        if self.state_for_handle(handle).unwrap_or(0) & 0x80 != 0 {
            self.set_native_mem_error(Self::MEM_PUR_ERR);
            return Self::MEM_PUR_ERR;
        }
        let Some(ptr) = PpcMemory::read_u32_be(memory, handle) else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        };
        if ptr != 0 && allocator.allocation_size(ptr).is_none() {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        }
        if PpcMemory::write_u32_be(memory, handle, 0).is_none() {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }

        if ptr != 0 {
            allocator.free(ptr);
            self.ptr_to_handle.remove(&ptr);
        }
        self.set_native_mem_error(Self::NO_ERR);
        Self::NO_ERR
    }

    /// Dispose a native or classic relocatable block from a native import.
    ///
    /// Classic disposal releases both allocator records without rewriting the
    /// freed master-pointer bytes. The stale reverse entry is intentionally
    /// retained until validated `RecoverHandle` observes reuse of that slot,
    /// preserving existing invalid-handle compatibility. Inside Macintosh:
    /// Memory (1992), pp. 2-34--2-35 and 2-53--2-54.
    pub(crate) fn dispose_process_handle_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
    ) -> bool {
        if self.native_allocation(handle).is_some() {
            return self.dispose_native_handle(memory, handle).is_some();
        }

        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::NO_ERR);
            return false;
        };
        if handle == 0 || allocator.allocation_size(handle) != Some(4) {
            self.set_native_mem_error(Self::NO_ERR);
            return false;
        }
        if self.state_for_handle(handle).unwrap_or(0) & 0x20 != 0 {
            self.set_native_mem_error(Self::NO_ERR);
            return false;
        }
        let Some(ptr) = PpcMemory::read_u32_be(memory, handle) else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return false;
        };
        if ptr != 0 && allocator.allocation_size(ptr).is_none() {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return false;
        }

        allocator.free(ptr);
        allocator.free(handle);
        self.handle_state_bits.remove(&handle);
        self.handle_high_locked.remove(&handle);
        self.set_native_mem_error(Self::NO_ERR);
        true
    }

    /// Change the logical size of a native nonrelocatable block in place.
    ///
    /// A nonrelocatable block cannot move, so growth can fail when another
    /// block occupies the following address range. Inside Macintosh: Memory
    /// (1992), pp. 2-42--2-43.
    pub(crate) fn set_native_ptr_size(
        &mut self,
        memory: &mut GuestAddressSpace,
        ptr: u32,
        size: u32,
    ) -> i16 {
        let Some(record) = self.native_allocator.as_ref().and_then(|allocator| {
            allocator
                .ptrs
                .iter()
                .find(|record| record.ptr == ptr)
                .copied()
        }) else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        };
        if size <= record.size {
            let allocator = self
                .native_allocator
                .as_mut()
                .expect("native allocator remains registered");
            allocator
                .ptrs
                .iter_mut()
                .find(|record| record.ptr == ptr)
                .expect("native pointer remains registered")
                .size = size;
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
            return Self::NO_ERR;
        }

        let Some(old_capacity) = Self::native_allocation_size(record.size) else {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        };
        let Some(new_capacity) = Self::native_allocation_size(size) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let Some(old_end) = record.ptr.checked_add(old_capacity) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let Some(heap) = self.native_heap_state() else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        if old_end != heap.heap_cursor {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }
        let allocation_limit = self.native_allocation_limit(heap.heap_limit);
        let Some((resize_ptr, new_end)) = Self::native_allocation_bounds(
            record.ptr,
            allocation_limit,
            new_capacity,
            |base, len| memory.readonly_allocation_overlap_end(base, len),
        ) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        if resize_ptr != record.ptr {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }
        if new_end > old_end && PpcMemory::read_u8(memory, old_end).is_none() {
            let Ok(growth) = usize::try_from(new_end - old_end) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            memory.add_region(old_end, vec![0; growth]);
        }
        if (old_end..new_end).any(|address| PpcMemory::write_u8(memory, address, 0).is_none()) {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }

        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        allocator
            .ptrs
            .iter_mut()
            .find(|record| record.ptr == ptr)
            .expect("native pointer remains registered")
            .size = size;
        allocator.heap.heap_cursor = new_end;
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.native_allocator_dirty = true;
        Self::NO_ERR
    }

    /// Recover the stable handle whose relocatable block starts at `ptr`.
    /// Inside Macintosh: Memory (1992), pp. 2-54--2-55.
    #[cfg(test)]
    pub(crate) fn recover_handle(&self, ptr: u32) -> Option<u32> {
        self.ptr_to_handle.get(&ptr)
    }

    /// Recover a handle only while its live master-pointer slot still names
    /// `ptr`. The reverse map is an index for the Memory Manager's conceptual
    /// master-pointer-table scan, so a reused or guest-mutated slot invalidates
    /// its cached entry. Inside Macintosh Volume V (1986), p. V-579.
    pub(crate) fn recover_handle_from_master_pointer(
        &self,
        ptr: u32,
        read_master_pointer: impl FnOnce(u32) -> Option<u32>,
    ) -> Option<u32> {
        let handle = self.ptr_to_handle.get(&ptr)?;
        if read_master_pointer(handle) == Some(ptr) {
            return Some(handle);
        }
        if self.ptr_to_handle.get(&ptr) == Some(handle) {
            self.ptr_to_handle.remove(&ptr);
        }
        None
    }

    /// Plan a native handle allocation without changing memory or free lists.
    /// Temporary-memory queries must use the same layout as TempNewHandle.
    fn native_handle_allocation_plan(
        &self,
        memory: &GuestAddressSpace,
        size: Option<u32>,
    ) -> Option<(
        ProcessHandleRecord,
        Option<u32>,
        Option<usize>,
        Option<usize>,
    )> {
        let required = match size {
            Some(size) => Self::native_allocation_size(size)?,
            None => 0,
        };
        let allocator = self.native_allocator.as_ref()?;
        let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);
        let reusable_handle_index = allocator
            .free_handle_blocks
            .iter()
            .enumerate()
            .filter_map(|(index, record)| {
                let handle_capacity = Self::native_allocation_size(4)?;
                let handle_fits = record
                    .handle
                    .checked_add(handle_capacity)
                    .is_some_and(|end| end <= allocation_limit);
                if record.ptr == 0 {
                    return handle_fits.then_some((index, 0));
                }
                let capacity = Self::native_allocation_size(record.capacity)?;
                (handle_fits
                    && required != 0
                    && capacity >= required
                    && record
                        .ptr
                        .checked_add(capacity)
                        .is_some_and(|end| end <= allocation_limit))
                .then_some((index, capacity))
            })
            .filter(|(_, capacity)| *capacity != 0)
            .min_by_key(|(_, capacity)| *capacity)
            .map(|(index, _)| index)
            .or_else(|| {
                allocator
                    .free_handle_blocks
                    .iter()
                    .enumerate()
                    .find(|(_, record)| {
                        record.ptr == 0
                            && record
                                .handle
                                .checked_add(Self::native_allocation_size(4).unwrap_or(0))
                                .is_some_and(|end| end <= allocation_limit)
                    })
                    .map(|(index, _)| index)
            });
        let mut reusable_ptr_index = None;
        let (record, next_cursor) = if let Some(index) = reusable_handle_index {
            let mut record = allocator.free_handle_blocks[index];
            let mut next_cursor = None;
            if record.ptr == 0 && required != 0 {
                reusable_ptr_index = allocator
                    .free_ptr_blocks
                    .iter()
                    .enumerate()
                    .filter_map(|(index, record)| {
                        let capacity = Self::native_allocation_size(record.size)?;
                        (capacity >= required
                            && record
                                .ptr
                                .checked_add(capacity)
                                .is_some_and(|end| end <= allocation_limit))
                        .then_some((index, capacity))
                    })
                    .min_by_key(|(_, capacity)| *capacity)
                    .map(|(index, _)| index);
                if let Some(index) = reusable_ptr_index {
                    record.ptr = allocator.free_ptr_blocks[index].ptr;
                } else {
                    let (ptr, next) = Self::native_allocation_bounds(
                        allocator.heap.heap_cursor,
                        allocation_limit,
                        required,
                        |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
                    )?;
                    record.ptr = ptr;
                    next_cursor = Some(next);
                }
                record.capacity = size.unwrap_or(0);
            }
            record.size = size.unwrap_or(0);
            (record, next_cursor)
        } else {
            let handle_required = Self::native_allocation_size(4)?;
            let (handle, after_handle) = Self::native_allocation_bounds(
                allocator.heap.heap_cursor,
                allocation_limit,
                handle_required,
                |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
            )?;
            let (ptr, after_ptr) = if required == 0 {
                (0, after_handle)
            } else {
                Self::native_allocation_bounds(
                    after_handle,
                    allocation_limit,
                    required,
                    |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
                )?
            };
            (
                ProcessHandleRecord {
                    handle,
                    ptr,
                    size: size.unwrap_or(0),
                    capacity: size.unwrap_or(0),
                },
                Some(after_ptr),
            )
        };

        Some((
            record,
            next_cursor,
            reusable_handle_index,
            reusable_ptr_index,
        ))
    }

    /// Largest aligned logical size the current native handle allocator can
    /// place, including its master pointer and reserved address ranges.
    /// Inside Macintosh: Memory (1992), pp. 2-79--2-80.
    pub(crate) fn native_temporary_max_size(&self, memory: &GuestAddressSpace) -> u32 {
        let mut low = 0u32;
        let mut high = i32::MAX as u32 / Self::NATIVE_HEAP_ALIGNMENT;
        while low < high {
            let middle = low + (high - low + 1) / 2;
            if self
                .native_handle_allocation_plan(memory, Some(middle * Self::NATIVE_HEAP_ALIGNMENT))
                .is_some()
            {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        low * Self::NATIVE_HEAP_ALIGNMENT
    }

    /// Allocate a native relocatable block and its stable master pointer.
    ///
    /// A handle addresses a nonrelocatable master pointer whose contents may
    /// change when the relocatable block moves. Inside Macintosh: Memory
    /// (1992), pp. 1-18--1-19 and 2-40--2-41.
    fn allocate_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        size: Option<u32>,
        clear: bool,
    ) -> u32 {
        let Some((record, next_cursor, reusable_handle_index, reusable_ptr_index)) =
            self.native_handle_allocation_plan(memory, size)
        else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };
        let required = Self::native_allocation_size(record.size).expect("planned handle size fits");

        if !Self::prepare_native_allocation(
            memory,
            record.handle,
            Self::native_allocation_size(4).expect("four-byte master pointer fits"),
            true,
        ) || (size.is_some()
            && !Self::prepare_native_allocation(memory, record.ptr, required, clear))
            || PpcMemory::write_u32_be(memory, record.handle, record.ptr).is_none()
        {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        }

        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        if let Some(index) = reusable_handle_index {
            allocator.free_handle_blocks.swap_remove(index);
        }
        if let Some(index) = reusable_ptr_index {
            allocator.take_ptr_block(index, required);
        }
        if let Some(next_cursor) = next_cursor {
            allocator.heap.heap_cursor = next_cursor;
        }
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.commit_new_handle_record(record, true);
        self.native_allocator_dirty = true;
        record.handle
    }

    /// Allocate a native master pointer initialized to NIL, with no data block.
    pub(crate) fn new_empty_native_handle(&mut self, memory: &mut GuestAddressSpace) -> u32 {
        self.allocate_native_handle(memory, None, false)
    }

    /// Compatibility wrapper for process-owned native callers that already
    /// use the native address-space backend. Ordinary InterfaceLib
    /// `NewHandle` imports use [`Self::new_handle`] so both ABIs share one
    /// request/result boundary.
    pub(crate) fn new_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        size: u32,
        clear: bool,
    ) -> u32 {
        let Some(request) =
            ProcessNewHandleRequest::from_unsigned(size, clear, ProcessHandleHeap::Current)
        else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };
        self.new_handle(request, ProcessNewHandleBackend::Native(memory))
            .handle
    }

    /// Allocate a native relocatable block containing a copy of `bytes`.
    ///
    /// `PtrToHand` and `HandToHand` both create a new relocatable block and
    /// copy existing bytes into it. Inside Macintosh: Memory (1992),
    /// pp. 2-60--2-63.
    pub(crate) fn copy_bytes_to_new_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        bytes: &[u8],
    ) -> u32 {
        let Ok(size) = u32::try_from(bytes.len()) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return 0;
        };
        let handle = self.new_native_handle(memory, size, false);
        let Some(record) = self.native_allocation(handle) else {
            return 0;
        };
        memory
            .write_bytes(record.ptr, bytes)
            .expect("allocated native handle storage remains writable");
        self.set_state_for_handle(handle, 0);
        handle
    }

    /// Materialize a native Resource Manager handle in the process heap.
    ///
    /// When resource loading is disabled, the stable master pointer is
    /// allocated immediately while its relocatable block remains `NIL`.
    /// Resource handles are purgeable and carry the resource bit. Inside
    /// Macintosh Volume I (1985), pp. I-118--I-120, and Inside Macintosh:
    /// Memory (1992), pp. 2-46--2-51.
    pub(crate) fn new_native_resource_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        bytes: Option<&[u8]>,
    ) -> u32 {
        let handle = if let Some(bytes) = bytes {
            self.copy_bytes_to_new_native_handle(memory, bytes)
        } else {
            let handle = self.new_native_handle(memory, 0, true);
            if handle != 0 && self.empty_native_handle(memory, handle) != Self::NO_ERR {
                let _ = self.dispose_native_handle(memory, handle);
                return 0;
            }
            handle
        };
        if handle != 0 {
            self.set_process_handle_purgeable(handle, true);
            self.set_process_handle_resource(handle, true);
        }
        handle
    }

    /// Populate an empty native Resource Manager handle without changing its
    /// stable master pointer. The allocation record, reverse handle index, and
    /// guest bytes become visible as one process-owned transaction. Inside
    /// Macintosh Volume I (1985), pp. I-118--I-120.
    pub(crate) fn load_native_resource_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
        bytes: &[u8],
    ) -> i16 {
        let Some(record) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if record.ptr != 0 {
            self.set_process_handle_purgeable(handle, true);
            self.set_process_handle_resource(handle, true);
            self.set_native_mem_error(Self::NO_ERR);
            return Self::NO_ERR;
        }
        let Ok(size) = u32::try_from(bytes.len()) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let result = self.set_native_handle_size(memory, handle, size);
        if result != Self::NO_ERR {
            return result;
        }
        let Some(updated) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if bytes.iter().copied().enumerate().any(|(offset, byte)| {
            PpcMemory::write_u8(memory, updated.ptr + offset as u32, byte).is_none()
        }) {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }
        self.set_process_handle_purgeable(handle, true);
        self.set_process_handle_resource(handle, true);
        self.set_native_mem_error(Self::NO_ERR);
        Self::NO_ERR
    }

    /// Publish a resource block referenced by a master pointer in an ordinary
    /// PEF mapping.
    ///
    /// The relocatable data consumes process heap space and participates in
    /// `RecoverHandle`, but the caller-owned master-pointer address must never
    /// enter the native handle free list. This preserves canonical PEF mapping
    /// priority while making its resource state immediately cross-ISA visible.
    pub(crate) fn publish_external_native_resource_handle(
        &mut self,
        handle: u32,
        ptr: u32,
        heap_cursor: u32,
    ) {
        if handle == 0 {
            return;
        }
        if ptr != 0 {
            self.ptr_to_handle.insert(ptr, handle);
        }
        self.set_process_handle_purgeable(handle, true);
        self.set_process_handle_resource(handle, true);
        if let Some(allocator) = &mut self.native_allocator {
            allocator.heap.heap_cursor = heap_cursor;
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
        }
    }

    /// Append bytes to a native relocatable block through its stable handle.
    ///
    /// `HandAndHand` leaves the source unchanged and grows the destination
    /// before appending the source bytes. Inside Macintosh: Memory (1992),
    /// pp. 2-64--2-65.
    pub(crate) fn append_bytes_to_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
        bytes: &[u8],
    ) -> i16 {
        let Some(record) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        let Ok(byte_count) = u32::try_from(bytes.len()) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let Some(new_size) = record.size.checked_add(byte_count) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let result = self.set_native_handle_size(memory, handle, new_size);
        if result != Self::NO_ERR {
            return result;
        }
        let destination = self
            .native_allocation(handle)
            .expect("successful native handle resize remains registered");
        if bytes.iter().copied().enumerate().any(|(offset, byte)| {
            PpcMemory::write_u8(memory, destination.ptr + record.size + offset as u32, byte)
                .is_none()
        }) {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }
        Self::NO_ERR
    }

    /// Append a snapshot to a process-owned handle from either CPU adapter.
    /// Inside Macintosh: Memory (1992), pp. 2-65--2-66.
    pub(crate) fn append_process_handle_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
        bytes: &[u8],
    ) -> i16 {
        let Some(ptr) = PpcMemory::read_u32_be(memory, handle).filter(|ptr| *ptr != 0) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if let Some(record) = self.native_allocation(handle) {
            if record.ptr != ptr || self.ptr_to_handle.get(&ptr) != Some(handle) {
                self.set_native_mem_error(Self::MEM_WZ_ERR);
                return Self::MEM_WZ_ERR;
            }
            let Some(new_size) = u32::try_from(bytes.len())
                .ok()
                .and_then(|count| record.size.checked_add(count))
            else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            if !memory.preflight_writable_range(handle, 4)
                || (new_size <= record.capacity && !memory.preflight_writable_range(ptr, new_size))
            {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
            return self.append_bytes_to_native_handle(memory, handle, bytes);
        }
        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if allocator.allocation_size(handle) != Some(4) {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }
        let Some(old_size) = allocator.allocation_size(ptr) else {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        };
        if self.ptr_to_handle.get(&ptr) != Some(handle) {
            self.set_native_mem_error(Self::MEM_WZ_ERR);
            return Self::MEM_WZ_ERR;
        }
        let Some(new_size) = u32::try_from(bytes.len())
            .ok()
            .and_then(|count| old_size.checked_add(count))
        else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let result = self.set_process_handle_size_from_native_import(memory, handle, new_size);
        if result != Self::NO_ERR {
            return result;
        }
        let destination = PpcMemory::read_u32_be(memory, handle)
            .expect("successful process handle resize retains its master slot");
        memory
            .write_bytes(destination + old_size, bytes)
            .expect("successful process handle resize preflights its backing range");
        Self::NO_ERR
    }

    pub(crate) fn dispose_native_handle(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
    ) -> Option<ProcessHandleRecord> {
        let Some((index, record)) = self
            .native_allocations
            .iter()
            .copied()
            .enumerate()
            .find(|(_, record)| record.handle == handle)
        else {
            self.set_native_mem_error(Self::NO_ERR);
            return None;
        };
        if PpcMemory::write_u32_be(memory, handle, 0).is_none() {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return None;
        }
        self.commit_dispose_native_handle(index, record);
        Some(record)
    }

    /// Change a native or classic relocatable block's logical size through
    /// the process-owned native address space.
    ///
    /// Native records retain their existing allocator policy. Classic
    /// handles use the shared four-byte bucket allocator, preserving larger
    /// recycled capacities and the logical prefix while making relocation a
    /// single process-manager transaction. A locked classic handle may grow
    /// only while its current bucket can hold the request. Resource and
    /// externally-owned handles are rejected because their backing metadata
    /// is not part of the generic Memory Manager record. Inside Macintosh:
    /// Memory (1992), pp. 2-40--2-43, 2-46--2-51.
    pub(crate) fn set_process_handle_size_from_native_import(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
        new_size: u32,
    ) -> i16 {
        if self.native_allocation(handle).is_some() {
            return self.set_native_handle_size(memory, handle, new_size);
        }

        let Some(allocator) = self.classic_allocator.clone() else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if handle == 0 || allocator.allocation_size(handle) != Some(4) {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }

        let state = self.state_for_handle(handle).unwrap_or(0);
        if state & 0x20 != 0 {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }

        let Some(master_ptr) = PpcMemory::read_u32_be(memory, handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        let (old_size, old_capacity) = if master_ptr == 0 {
            (0, 0)
        } else {
            let Some(old_size) = allocator.allocation_size(master_ptr) else {
                self.set_native_mem_error(Self::MEM_WZ_ERR);
                return Self::MEM_WZ_ERR;
            };
            let Some(old_capacity) = allocator.allocation_capacity(master_ptr) else {
                self.set_native_mem_error(Self::MEM_WZ_ERR);
                return Self::MEM_WZ_ERR;
            };
            if self.ptr_to_handle.get(&master_ptr) != Some(handle)
                || old_size > old_capacity
                || master_ptr == handle
                || master_ptr
                    .checked_add(old_capacity)
                    .is_none()
                || handle
                    .checked_add(4)
                    .is_some_and(|master_end| {
                        master_ptr < master_end
                            && handle < master_ptr.saturating_add(old_capacity)
                    })
            {
                self.set_native_mem_error(Self::MEM_WZ_ERR);
                return Self::MEM_WZ_ERR;
            }
            (old_size, old_capacity)
        };

        let Some(new_capacity) = SharedClassicHeapAllocator::checked_allocation_bucket_size(
            new_size,
        ) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        // The master slot is part of the commit contract even when the
        // pointer remains stable. Write-back of identical bytes verifies that
        // an ordinary/PEF read-only mapping cannot be mistaken for a classic
        // master pointer without changing any guest-visible value.
        let master_bytes = master_ptr.to_be_bytes();
        if !memory.preflight_writable_range(handle, 4) {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }

        if master_ptr == 0 && new_size == 0 {
            self.set_native_mem_error(Self::NO_ERR);
            return Self::NO_ERR;
        }

        if new_capacity <= old_capacity && master_ptr != 0 {
            if !memory.preflight_writable_range(master_ptr, new_capacity)
                || (new_size < old_size
                    && !memory.preflight_writable_range(
                        master_ptr
                            .checked_add(new_size)
                            .expect("new size fits in the validated allocation"),
                        old_size - new_size,
                    ))
            {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
            if new_size < old_size {
                let tail = vec![0; (old_size - new_size) as usize];
                memory
                    .write_bytes(
                        master_ptr
                            .checked_add(new_size)
                            .expect("new size fits in the validated allocation"),
                        &tail,
                    )
                    .expect("the writable classic tail was preflighted");
            }
            allocator.set_allocation_size(master_ptr, new_size);
            self.set_native_mem_error(Self::NO_ERR);
            return Self::NO_ERR;
        }

        if state & 0x80 != 0 {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }

        let Some(plan) = allocator.allocation_plan(
            new_size,
            4,
            self.classic_heap_ceiling(),
        ) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let new_ptr = plan.address;
        let new_capacity = plan.capacity();
        if new_ptr == handle
            || master_ptr
                .checked_add(old_capacity)
                .is_some_and(|old_end| {
                    new_ptr < old_end
                        && master_ptr < new_ptr.saturating_add(new_capacity)
                })
            || allocator.allocation_size(new_ptr).is_some()
            || self
                .ptr_to_handle
                .get(&new_ptr)
                .is_some_and(|mapped_handle| mapped_handle != handle)
        {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }

        let copy_len = old_size.min(new_size);
        let Ok(copy_len) = usize::try_from(copy_len) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let mut prefix = vec![0; copy_len];
        if copy_len > 0 && memory.read_bytes_into(master_ptr, &mut prefix).is_none() {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }

        if !memory.preflight_writable_range(new_ptr, new_capacity) {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }
        let mut destination_before = vec![0; copy_len];
        if copy_len > 0 && memory.read_bytes_into(new_ptr, &mut destination_before).is_none() {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }
        if memory.write_bytes(new_ptr, &prefix).is_none() {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        }

        if memory.write_bytes(handle, &new_ptr.to_be_bytes()).is_none() {
            if copy_len > 0 {
                let _ = memory.write_bytes(new_ptr, &destination_before);
            }
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }

        if !allocator.commit_allocation_plan(plan) {
            let _ = memory.write_bytes(handle, &master_bytes);
            if copy_len > 0 {
                let _ = memory.write_bytes(new_ptr, &destination_before);
            }
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }
        if master_ptr != 0 {
            allocator.free(master_ptr);
            if self.ptr_to_handle.get(&master_ptr) == Some(handle) {
                self.ptr_to_handle.remove(&master_ptr);
            }
        }
        self.ptr_to_handle.insert(new_ptr, handle);
        self.set_native_mem_error(Self::NO_ERR);
        Self::NO_ERR
    }

    pub(crate) fn set_native_handle_size(
        &mut self,
        memory: &mut GuestAddressSpace,
        handle: u32,
        size: u32,
    ) -> i16 {
        let Some(mut record) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        };
        if PpcMemory::read_u32_be(memory, handle) != Some(record.ptr) {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Self::NIL_HANDLE_ERR;
        }
        if size <= record.capacity {
            record.size = size;
            self.set_native_allocation_record(record);
            self.set_native_mem_error(Self::NO_ERR);
            return Self::NO_ERR;
        }
        if record.ptr == 0 {
            let Some(required) = Self::native_allocation_size(size) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            let Some(allocator) = self.native_allocator.as_ref() else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);
            let reusable_ptr_index = allocator
                .free_ptr_blocks
                .iter()
                .enumerate()
                .filter_map(|(index, free)| {
                    let capacity = Self::native_allocation_size(free.size)?;
                    (capacity >= required
                        && free
                            .ptr
                            .checked_add(capacity)
                            .is_some_and(|end| end <= allocation_limit))
                    .then_some((index, capacity))
                })
                .min_by_key(|(_, capacity)| *capacity)
                .map(|(index, _)| index);
            let (new_ptr, next_cursor) = if let Some(index) = reusable_ptr_index {
                (allocator.free_ptr_blocks[index].ptr, None)
            } else {
                let Some((ptr, next)) = Self::native_allocation_bounds(
                    allocator.heap.heap_cursor,
                    allocation_limit,
                    required,
                    |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
                ) else {
                    self.set_native_mem_error(Self::MEM_FULL_ERR);
                    return Self::MEM_FULL_ERR;
                };
                (ptr, Some(next))
            };
            if !Self::prepare_native_allocation(memory, new_ptr, required, true)
                || PpcMemory::write_u32_be(memory, handle, new_ptr).is_none()
            {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
            record.ptr = new_ptr;
            record.size = size;
            record.capacity = size;
            self.set_native_allocation_record(record);
            self.ptr_to_handle.insert(new_ptr, handle);
            self.native_handle_ptrs.insert(new_ptr);
            let allocator = self
                .native_allocator
                .as_mut()
                .expect("native allocator remains registered");
            if let Some(index) = reusable_ptr_index {
                allocator.take_ptr_block(index, required);
            }
            if let Some(next_cursor) = next_cursor {
                allocator.heap.heap_cursor = next_cursor;
            }
            allocator.heap.last_mem_error = Self::NO_ERR;
            self.native_allocator_dirty = true;
            return Self::NO_ERR;
        }
        let Some(old_aligned) = Self::native_allocation_size(record.capacity) else {
            self.set_native_mem_error(Self::PARAM_ERR);
            return Self::PARAM_ERR;
        };
        let Some(new_aligned) = Self::native_allocation_size(size) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let Some(allocator) = self.native_allocator.as_ref() else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);
        let can_extend_last = record.ptr.checked_add(old_aligned)
            == Some(allocator.heap.heap_cursor)
            && Self::native_allocation_bounds(
                record.ptr,
                allocation_limit,
                new_aligned,
                |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
            )
            .is_some_and(|(ptr, _)| ptr == record.ptr);
        // A relocated block may land in any free block large enough, like a
        // fresh NewHandle. Inside Macintosh: Memory (1992), pp. 2-40--2-41.
        let reusable_ptr_index = (!can_extend_last)
            .then(|| {
                allocator
                    .free_ptr_blocks
                    .iter()
                    .enumerate()
                    .filter_map(|(index, free)| {
                        let capacity = Self::native_allocation_size(free.size)?;
                        (capacity >= new_aligned
                            && free
                                .ptr
                                .checked_add(capacity)
                                .is_some_and(|end| end <= allocation_limit))
                        .then_some((index, capacity))
                    })
                    .min_by_key(|(_, capacity)| *capacity)
                    .map(|(index, _)| index)
            })
            .flatten();
        let (new_ptr, next_cursor) = if can_extend_last {
            (record.ptr, record.ptr.checked_add(new_aligned))
        } else if let Some(index) = reusable_ptr_index {
            (
                allocator.free_ptr_blocks[index].ptr,
                Some(allocator.heap.heap_cursor),
            )
        } else {
            let Some((ptr, next)) = Self::native_allocation_bounds(
                allocator.heap.heap_cursor,
                allocation_limit,
                new_aligned,
                |ptr, len| memory.readonly_allocation_overlap_end(ptr, len),
            ) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Self::MEM_FULL_ERR;
            };
            (ptr, Some(next))
        };
        let Some(next_cursor) = next_cursor else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        };
        // Locked blocks may grow in place but cannot move to a new block.
        // Inside Macintosh: Memory (1992), pp. 2-40--2-41. An empty block
        // holds no bytes the application could address, so it may still
        // move. This heap keeps master pointers between data blocks, unlike
        // the separate master-pointer blocks of the real Memory Manager
        // (pp. 1-18--1-20), so an empty block reusing a small freed gap can
        // have no room to grow. Quake's options dialog locks each empty
        // NewHandle before SetHandleSize and crashes if that fails.
        if new_ptr != record.ptr
            && record.size != 0
            && self.state_for_handle(handle).unwrap_or(0) & 0x80 != 0
        {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Self::MEM_FULL_ERR;
        }
        if new_ptr == record.ptr {
            // Keep the live prefix in place. Preflight uses bounded bulk
            // chunks; clearing starts at the logical end, including stale
            // capacity left by a previous shrink, just as relocation does.
            let tail_ptr = new_ptr + record.size;
            if !memory.preflight_writable_range(new_ptr, record.size)
                || !Self::prepare_native_allocation(
                    memory,
                    tail_ptr,
                    new_aligned - record.size,
                    true,
                )
            {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
        } else {
            let mut bytes = Vec::with_capacity(record.size as usize);
            for offset in 0..record.size {
                let Some(byte) = PpcMemory::read_u8(memory, record.ptr + offset) else {
                    self.set_native_mem_error(Self::PARAM_ERR);
                    return Self::PARAM_ERR;
                };
                bytes.push(byte);
            }
            if !Self::prepare_native_allocation(memory, new_ptr, new_aligned, true)
                || bytes.iter().copied().enumerate().any(|(offset, byte)| {
                    PpcMemory::write_u8(memory, new_ptr + offset as u32, byte).is_none()
                })
                || PpcMemory::write_u32_be(memory, handle, new_ptr).is_none()
            {
                self.set_native_mem_error(Self::PARAM_ERR);
                return Self::PARAM_ERR;
            }
        }
        let old = record;
        self.ptr_to_handle.remove(&record.ptr);
        self.native_handle_ptrs.remove(&record.ptr);
        record.ptr = new_ptr;
        record.size = size;
        record.capacity = size;
        self.set_native_allocation_record(record);
        self.ptr_to_handle.insert(new_ptr, handle);
        self.native_handle_ptrs.insert(new_ptr);
        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        if let Some(index) = reusable_ptr_index {
            allocator.take_ptr_block(index, new_aligned);
        }
        allocator.heap.heap_cursor = next_cursor;
        if new_ptr != old.ptr {
            allocator.release_ptr_block(old.ptr, old.capacity);
        }
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.native_allocator_dirty = true;
        Self::NO_ERR
    }

    /// Replace a native relocatable block while its process address space is
    /// attached to the serialized 68K adapter.
    ///
    /// A handle remains stable while its master pointer may change when the
    /// block grows. Inside Macintosh: Memory (1992), pp. 1-18--1-19 and
    /// 2-40--2-41.
    pub(crate) fn replace_native_handle_bytes(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        expected_ptr: u32,
        bytes: &[u8],
    ) -> Result<(u32, u32), i16> {
        self.replace_native_handle_bytes_with_relocation(bus, handle, expected_ptr, bytes, false)
    }

    fn replace_native_handle_bytes_with_relocation(
        &mut self,
        bus: &mut MacMemoryBus,
        handle: u32,
        expected_ptr: u32,
        bytes: &[u8],
        force_relocation: bool,
    ) -> Result<(u32, u32), i16> {
        let Some(record) = self.native_allocation(handle) else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        };
        let current_ptr = bus.read_long(handle);
        if current_ptr != expected_ptr
            || record.ptr != current_ptr
            || (current_ptr == 0 && !force_relocation)
        {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        }
        let Ok(size) = u32::try_from(bytes.len()) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let Some(new_aligned) = Self::native_allocation_size(size) else {
            self.set_native_mem_error(Self::MEM_FULL_ERR);
            return Err(Self::MEM_FULL_ERR);
        };
        let Some(allocator) = self.native_allocator.as_ref() else {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        };
        let allocation_limit = self.native_allocation_limit(allocator.heap.heap_limit);

        let mut new_ptr = record.ptr;
        let mut new_cursor = allocator.heap.heap_cursor;
        let mut new_capacity = record.capacity;
        let mut recycled_ptr_index = None;
        if force_relocation {
            recycled_ptr_index = allocator
                .free_ptr_blocks
                .iter()
                .enumerate()
                .filter_map(|(index, free)| {
                    let capacity = Self::native_allocation_size(free.size)?;
                    (free.ptr != current_ptr
                        && capacity >= new_aligned
                        && free
                            .ptr
                            .checked_add(capacity)
                            .is_some_and(|end| end <= allocation_limit))
                        .then_some((index, capacity))
                })
                .min_by_key(|(_, capacity)| *capacity)
                .map(|(index, _)| index);
            if let Some(index) = recycled_ptr_index {
                new_ptr = allocator.free_ptr_blocks[index].ptr;
            } else {
                let Some((ptr, next)) = Self::native_allocation_bounds(
                    allocator.heap.heap_cursor,
                    allocation_limit,
                    new_aligned,
                    |ptr, len| bus.foreign_readonly_allocation_overlap_end(ptr, len),
                ) else {
                    self.set_native_mem_error(Self::MEM_FULL_ERR);
                    return Err(Self::MEM_FULL_ERR);
                };
                new_ptr = ptr;
                new_cursor = next;
            }
            new_capacity = size;
        } else if size > record.capacity {
            let Some(old_aligned) = Self::native_allocation_size(record.capacity) else {
                self.set_native_mem_error(Self::MEM_FULL_ERR);
                return Err(Self::MEM_FULL_ERR);
            };
            let can_extend_last = record.ptr.checked_add(old_aligned)
                == Some(allocator.heap.heap_cursor)
                && Self::native_allocation_bounds(
                    record.ptr,
                    allocation_limit,
                    new_aligned,
                    |ptr, len| bus.foreign_readonly_allocation_overlap_end(ptr, len),
                )
                .is_some_and(|(ptr, _)| ptr == record.ptr);
            if can_extend_last {
                new_cursor = record.ptr + new_aligned;
            } else {
                let Some((ptr, next)) = Self::native_allocation_bounds(
                    allocator.heap.heap_cursor,
                    allocation_limit,
                    new_aligned,
                    |ptr, len| bus.foreign_readonly_allocation_overlap_end(ptr, len),
                ) else {
                    self.set_native_mem_error(Self::MEM_FULL_ERR);
                    return Err(Self::MEM_FULL_ERR);
                };
                new_ptr = ptr;
                new_cursor = next;
            }
            new_capacity = size;
        }

        if bus.write_foreign_bytes(new_ptr, bytes).is_none()
            || (new_ptr != current_ptr
                && bus
                    .write_foreign_bytes(handle, &new_ptr.to_be_bytes())
                    .is_none())
        {
            self.set_native_mem_error(Self::NIL_HANDLE_ERR);
            return Err(Self::NIL_HANDLE_ERR);
        }

        let updated = ProcessHandleRecord {
            handle,
            ptr: new_ptr,
            size,
            capacity: new_capacity,
        };
        self.set_native_allocation_record(updated);
        self.ptr_to_handle.remove(&current_ptr);
        self.ptr_to_handle.insert(new_ptr, handle);
        self.native_handle_ptrs.remove(&current_ptr);
        self.native_handle_ptrs.insert(new_ptr);
        let allocator = self
            .native_allocator
            .as_mut()
            .expect("native allocator remains registered");
        if let Some(index) = recycled_ptr_index {
            allocator.take_ptr_block(index, new_aligned);
        }
        allocator.heap.heap_cursor = new_cursor;
        if new_ptr != current_ptr && current_ptr != 0 {
            allocator.release_ptr_block(current_ptr, record.capacity);
        }
        allocator.heap.last_mem_error = Self::NO_ERR;
        self.native_allocator_dirty = true;
        Ok((current_ptr, new_ptr))
    }

    pub(crate) fn publish_native_allocator(
        &mut self,
        heap: ProcessNativeHeapState,
        ptrs: &[ProcessPtrRecord],
        free_ptr_blocks: &[ProcessPtrRecord],
        free_handle_blocks: &[ProcessHandleRecord],
    ) {
        let allocator = self
            .native_allocator
            .get_or_insert_with(|| ProcessNativeAllocatorState {
                initial_heap: heap,
                heap,
                ptrs: Vec::new(),
                free_ptr_blocks: Vec::new(),
                free_handle_blocks: Vec::new(),
                unprepared_fragments: BTreeSet::new(),
            });
        allocator.heap = heap;
        if allocator.ptrs != ptrs {
            allocator.ptrs.clear();
            allocator.ptrs.extend_from_slice(ptrs);
        }
        if allocator.free_ptr_blocks != free_ptr_blocks {
            allocator.free_ptr_blocks.clear();
            allocator.free_ptr_blocks.extend_from_slice(free_ptr_blocks);
        }
        if allocator.free_handle_blocks != free_handle_blocks {
            allocator.free_handle_blocks.clear();
            allocator
                .free_handle_blocks
                .extend_from_slice(free_handle_blocks);
        }
        self.native_allocator_dirty = false;
    }

    #[cfg(test)]
    pub(crate) fn native_allocator_update(&self) -> Option<ProcessNativeAllocatorState> {
        self.native_allocator_dirty
            .then(|| self.native_allocator.clone())
            .flatten()
    }

    pub(crate) fn native_allocator_snapshot(&self) -> Option<ProcessNativeAllocatorState> {
        self.native_allocator.clone()
    }

    pub(crate) fn native_heap_state(&self) -> Option<ProcessNativeHeapState> {
        self.native_allocator
            .as_ref()
            .map(|allocator| allocator.heap)
    }

    pub(crate) fn native_ptr_records(&self) -> &[ProcessPtrRecord] {
        self.native_allocator
            .as_ref()
            .map_or(&[], |allocator| allocator.ptrs.as_slice())
    }

    pub(crate) fn native_free_ptr_blocks(&self) -> &[ProcessPtrRecord] {
        self.native_allocator
            .as_ref()
            .map_or(&[], |allocator| allocator.free_ptr_blocks.as_slice())
    }

    #[cfg(test)]
    pub(crate) fn native_allocator(&self) -> Option<&ProcessNativeAllocatorState> {
        self.native_allocator.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn set_native_allocation(&mut self, record: ProcessHandleRecord) {
        self.set_native_allocation_record(record);
    }

    #[cfg(test)]
    pub(crate) fn mutate_native_allocator(
        &mut self,
        mutation: impl FnOnce(&mut ProcessNativeAllocatorState),
    ) {
        mutation(
            self.native_allocator
                .as_mut()
                .expect("native allocator registered"),
        );
        self.native_allocator_dirty = true;
    }

    pub(crate) fn handle_for_ptr(&self, ptr: u32) -> Option<u32> {
        self.ptr_to_handle.get(&ptr)
    }

    #[cfg(test)]
    pub(crate) fn track_handle_ptr(&mut self, ptr: u32, handle: u32) -> Option<u32> {
        self.ptr_to_handle.insert(ptr, handle)
    }

    fn assert_can_adopt_handle_metadata(&self, source: &Self) {
        if let Some(source_allocator) = source.classic_allocator.as_ref() {
            assert!(
                self.classic_allocator.is_none(),
                "cannot adopt a standalone classic heap into an attached process allocator"
            );
            source_allocator.assert_owned_by(Rc::as_ptr(&source.classic_owner) as usize);
        }
        if let (Some(target_limit), Some(source_limit)) =
            (self.classic_heap_limit, source.classic_heap_limit)
        {
            assert_eq!(
                target_limit, source_limit,
                "cannot adopt process Memory Managers with different classic heap ceilings"
            );
        }
    }

    fn adopt_application_heap_limit(&mut self, source: &mut Self) {
        // The process owner is authoritative when an adapter is attached
        // after another ISA has already established a limit that is valid in
        // the source address space. A native adapter cannot use a classic
        // limit below its current native heap cursor (or above its mapped
        // ceiling), however; carry the native launch value in that case so
        // attaching a companion does not make every native allocation fail.
        let source_limit = source.application_heap_limit.take();
        let target_limit_is_compatible = self.application_heap_limit.is_none_or(|limit| {
            source.native_heap_state().is_none_or(|heap| {
                limit >= heap.heap_cursor && limit <= heap.heap_limit
            })
        });
        if target_limit_is_compatible {
            if self.application_heap_limit.is_none() {
                self.application_heap_limit = source_limit;
            }
        } else {
            self.application_heap_limit = source_limit;
        }
    }

    fn adopt_handle_metadata(&mut self, source: &mut Self) {
        self.assert_can_adopt_handle_metadata(source);
        if let Some(source_allocator) = source.classic_allocator.as_ref() {
            source_allocator.transfer_owner(
                Rc::as_ptr(&source.classic_owner) as usize,
                Rc::as_ptr(&self.classic_owner) as usize,
            );
            self.classic_allocator = source.classic_allocator.take();
            self.classic_heap_limit = source.classic_heap_limit.take();
        }
        if self.ptr_to_handle.ptr_eq(&source.ptr_to_handle)
            && self.handle_state_bits.ptr_eq(&source.handle_state_bits)
            && self.handle_high_locked.ptr_eq(&source.handle_high_locked)
        {
            return;
        }
        self.ptr_to_handle
            .extend(source.ptr_to_handle.take_entries());
        self.handle_state_bits
            .extend(source.handle_state_bits.take_entries());
        self.handle_high_locked
            .extend(source.handle_high_locked.take_entries());
        if self.native_allocations.is_empty() {
            self.native_allocations
                .append(&mut source.native_allocations);
            self.native_handle_ptrs
                .extend(source.native_handle_ptrs.drain());
            self.native_handles.extend(source.native_handles.drain());
        }
    }

    fn native_allocator_is_pristine(&self) -> bool {
        self.native_allocations.is_empty()
            && self.native_handle_ptrs.is_empty()
            && self.native_handles.is_empty()
            && self.native_allocator.as_ref().is_none_or(|allocator| {
                allocator.heap == allocator.initial_heap
                    && allocator.ptrs.is_empty()
                    && allocator.free_ptr_blocks.is_empty()
                    && allocator.free_handle_blocks.is_empty()
            })
    }

    fn assert_can_adopt_native_allocator(&self, source: &Self) {
        assert!(
            self.native_allocator_is_pristine() || source.native_allocator_is_pristine(),
            "cannot attach two populated native allocators"
        );
    }

    /// Transfer one standalone native allocator into the process owner.
    ///
    /// An allocator with no state beyond its launch-time heap baseline may be
    /// discarded. A populated allocator instead replaces a pristine target,
    /// leaving no second owner behind after attachment.
    fn adopt_native_allocator(&mut self, source: &mut Self) {
        self.assert_can_adopt_native_allocator(source);
        let target_is_pristine = self.native_allocator_is_pristine();
        let source_is_pristine = source.native_allocator_is_pristine();
        let source_supplies_allocator = !source_is_pristine
            || (self.native_allocator.is_none() && source.native_allocator.is_some());

        if target_is_pristine && source_supplies_allocator {
            self.native_allocator = source.native_allocator.take();
            self.native_allocator_dirty = source.native_allocator_dirty;
            self.native_allocations = std::mem::take(&mut source.native_allocations);
            self.native_handle_ptrs = std::mem::take(&mut source.native_handle_ptrs);
            self.native_handles = std::mem::take(&mut source.native_handles);
        }

        source.native_allocator = None;
        source.native_allocator_dirty = false;
        source.native_allocations.clear();
        source.native_handle_ptrs.clear();
        source.native_handles.clear();
    }

    /// Reject an incompatible Memory Manager handoff before either owner is
    /// modified.
    pub(crate) fn assert_can_adopt_process_memory_manager(&self, source: &Self) {
        self.assert_can_adopt_native_allocator(source);
        self.assert_can_adopt_handle_metadata(source);
    }

    /// Transfer every standalone allocator and handle index into one process
    /// owner after all compatibility checks have passed.
    pub(crate) fn adopt_process_memory_manager(&mut self, source: &mut Self) {
        self.assert_can_adopt_process_memory_manager(source);
        // Resolve the application boundary while the source still exposes its
        // native heap ceiling; native allocator adoption clears that source
        // projection as part of transferring ownership.
        self.adopt_application_heap_limit(source);
        self.adopt_native_allocator(source);
        self.adopt_handle_metadata(source);
    }

    #[cfg(test)]
    pub(crate) fn handle_state(&self, handle: u32) -> u8 {
        self.state_for_handle(handle).unwrap_or(0)
    }
}

/// Canonical owner for state that belongs to one emulated process rather than
/// to either of its CPU ABI adapters.
///
/// `FixtureRunner` owns this context and serializes all adapter access through
/// its mutable borrow.
#[derive(Debug)]
pub(crate) struct ProcessContext {
    cfm: crate::cfm::CfmState,
    memory: Vec<ProcessMemoryRegion>,
    memory_manager: SharedProcessMemoryManager,
    tick_state: SharedProcessTickState,
    event_queue: SharedProcessEventQueue,
    input_state: SharedProcessInputState,
    menu_tracking: SharedProcessMenuTracking,
    window_list: SharedProcessWindowList,
    pending_native_menu_selection: SharedNativeMenuSelection,
    guest_calls: SharedGuestCallStack,
    apple_event_handlers: SharedProcessAppleEventHandlers,
    apple_event_launch_state: SharedProcessAppleEventLaunchState,
    apple_event_descriptors: SharedProcessAppleEventDescriptors,
    file_system: SharedProcessFileSystem,
    sound_manager: SharedProcessSoundManager,
    timer_tasks: SharedProcessTimerTasks,
    vbl_tasks: SharedProcessVblTasks,
    callback_scheduling: SharedProcessCallbackScheduling,
    mixed_mode_m68k: SharedProcessMixedModeM68kState,
    scrap_state: SharedProcessScrapState,
    control_manager: SharedProcessControlManager,
    list_manager: SharedProcessListManager,
    collection_manager: SharedProcessCollectionManager,
    drag_manager: SharedProcessDragManager,
    text_edit_manager: SharedProcessTextEditManager,
    dialog_text: SharedProcessDialogText,
    cursor_state: SharedProcessCursorState,
    quickdraw_op_colors: SharedProcessQuickDrawOpColors,
    quickdraw_hilite_colors: SharedProcessQuickDrawHiliteColors,
    quickdraw_pixel_states: SharedProcessQuickDrawPixelStates,
    current_graphics_port: SharedProcessGraphicsPort,
    current_graphics_device: SharedProcessGraphicsDevice,
    quickdraw_error: SharedProcessQuickDrawError,
    device_clut: SharedProcessDisplayClut,
    color_manager_clut: SharedProcessDisplayClut,
    display_gamma: SharedProcessDisplayGamma,
}

/// Scoped shared handles for services constructed directly from a process.
///
/// This bundle carries capabilities to the existing owners. It does not clone
/// their values or retain a separate menu view.
#[derive(Debug)]
pub(crate) struct MigratedProcessHandles {
    pub(crate) ticks: SharedProcessTickState,
    pub(crate) execution: SharedGuestCallStack,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MigratedServiceConflict {
    Ticks,
    Execution,
}

#[derive(Debug)]
enum TickAdoption {
    AlreadyShared {
        process: SharedProcessTickState,
        expected_process_tick: u32,
    },
    DetachedSeed {
        process: SharedProcessTickState,
        adapter: SharedProcessTickState,
        adapter_seed: u32,
        expected_process_tick: u32,
    },
}

#[derive(Debug)]
enum ExecutionAdoption {
    AlreadyShared {
        process: SharedGuestCallStack,
    },
    Detached {
        process: SharedGuestCallStack,
        adapter: SharedGuestCallStack,
        process_pristine: bool,
        adapter_pristine: bool,
    },
}

/// Single-use proof that both selected services can be adopted together.
#[derive(Debug)]
pub(crate) struct MigratedServiceAdoption {
    ticks: TickAdoption,
    execution: ExecutionAdoption,
}

impl TickAdoption {
    fn validate(
        &self,
        process_tick: &SharedProcessTickState,
        adapter_tick: &SharedProcessTickState,
    ) {
        match self {
            Self::AlreadyShared {
                process,
                expected_process_tick,
            } => {
                assert!(process.ptr_eq(process_tick));
                assert!(process.ptr_eq(adapter_tick));
                assert_eq!(process.current_tick(), *expected_process_tick);
            }
            Self::DetachedSeed {
                process,
                adapter,
                adapter_seed,
                expected_process_tick,
            } => {
                assert!(process.ptr_eq(process_tick));
                assert!(adapter.ptr_eq(adapter_tick));
                assert!(!process.ptr_eq(adapter));
                assert_eq!(process.current_tick(), *expected_process_tick);
                assert_eq!(adapter.current_tick(), *adapter_seed);
            }
        }
    }

    fn commit(
        self,
        process_tick: &SharedProcessTickState,
        adapter_tick: &mut SharedProcessTickState,
    ) {
        match self {
            Self::AlreadyShared { .. } => {}
            Self::DetachedSeed {
                adapter_seed,
                expected_process_tick,
                ..
            } => {
                if expected_process_tick == 0 && adapter_seed != 0 {
                    process_tick.set_tick(adapter_seed);
                }
                *adapter_tick = process_tick.shared_handle();
            }
        }
    }
}

impl ExecutionAdoption {
    fn validate(&self, process_calls: &SharedGuestCallStack, adapter: &ExecutionMenuViews) {
        assert!(adapter.is_coherent());
        match self {
            Self::AlreadyShared { process } => {
                assert!(process.ptr_eq(process_calls));
                assert!(process.ptr_eq(adapter.calls()));
            }
            Self::Detached {
                process,
                adapter: expected_adapter,
                process_pristine,
                adapter_pristine,
            } => {
                assert!(process.ptr_eq(process_calls));
                assert!(expected_adapter.ptr_eq(adapter.calls()));
                assert!(!process.ptr_eq(expected_adapter));
                assert_eq!(process.is_pristine(), *process_pristine);
                assert_eq!(expected_adapter.is_pristine(), *adapter_pristine);
            }
        }
    }

    fn commit(self, adapter: &mut ExecutionMenuViews) {
        if let Self::Detached { process, .. } = self {
            adapter.install_process_calls(&process);
        }
    }
}

impl Default for ProcessContext {
    fn default() -> Self {
        let guest_calls = SharedGuestCallStack::default();
        Self {
            cfm: crate::cfm::CfmState::default(),
            memory: Vec::new(),
            memory_manager: SharedProcessMemoryManager::default(),
            tick_state: SharedProcessTickState::default(),
            event_queue: SharedProcessEventQueue::default(),
            input_state: SharedProcessInputState::default(),
            menu_tracking: guest_calls.menu_tracking_view().into(),
            window_list: SharedProcessWindowList::default(),
            pending_native_menu_selection: SharedNativeMenuSelection::default(),
            guest_calls,
            apple_event_handlers: SharedProcessAppleEventHandlers::default(),
            apple_event_launch_state: SharedProcessAppleEventLaunchState::default(),
            apple_event_descriptors: SharedProcessAppleEventDescriptors::default(),
            file_system: SharedProcessFileSystem::default(),
            sound_manager: SharedProcessSoundManager::default(),
            timer_tasks: SharedProcessTimerTasks::default(),
            vbl_tasks: SharedProcessVblTasks::default(),
            callback_scheduling: SharedProcessCallbackScheduling::default(),
            mixed_mode_m68k: SharedProcessMixedModeM68kState::default(),
            scrap_state: SharedProcessScrapState::default(),
            control_manager: SharedProcessControlManager::default(),
            list_manager: SharedProcessListManager::default(),
            collection_manager: SharedProcessCollectionManager::default(),
            drag_manager: SharedProcessDragManager::default(),
            text_edit_manager: SharedProcessTextEditManager::default(),
            dialog_text: SharedProcessDialogText::default(),
            cursor_state: SharedProcessCursorState::default(),
            quickdraw_op_colors: SharedProcessQuickDrawOpColors::default(),
            quickdraw_hilite_colors: SharedProcessQuickDrawHiliteColors::default(),
            quickdraw_pixel_states: SharedProcessQuickDrawPixelStates::default(),
            current_graphics_port: SharedProcessGraphicsPort::default(),
            current_graphics_device: SharedProcessGraphicsDevice::default(),
            quickdraw_error: SharedProcessQuickDrawError::default(),
            device_clut: SharedProcessDisplayClut::default(),
            color_manager_clut: SharedProcessDisplayClut::default(),
            display_gamma: SharedProcessDisplayGamma::default(),
        }
    }
}

impl ProcessContext {
    pub(crate) fn migrated_handles(&self) -> MigratedProcessHandles {
        assert!(self.menu_tracking.is_view_of(&self.guest_calls));
        MigratedProcessHandles {
            ticks: self.tick_state.shared_handle(),
            execution: self.guest_calls.shared_handle(),
        }
    }

    pub(crate) fn preflight_migrated_adoption(
        &self,
        adapter_tick: &SharedProcessTickState,
        adapter_execution: &ExecutionMenuViews,
        expected_process_tick_at_commit: u32,
    ) -> Result<MigratedServiceAdoption, MigratedServiceConflict> {
        assert!(self.menu_tracking.is_view_of(&self.guest_calls));
        assert!(adapter_execution.is_coherent());

        let ticks = if adapter_tick.ptr_eq(&self.tick_state) {
            TickAdoption::AlreadyShared {
                process: self.tick_state.shared_handle(),
                expected_process_tick: expected_process_tick_at_commit,
            }
        } else {
            let adapter_seed = adapter_tick.current_tick();
            if adapter_seed != 0
                && expected_process_tick_at_commit != 0
                && adapter_seed != expected_process_tick_at_commit
            {
                return Err(MigratedServiceConflict::Ticks);
            }
            TickAdoption::DetachedSeed {
                process: self.tick_state.shared_handle(),
                adapter: adapter_tick.shared_handle(),
                adapter_seed,
                expected_process_tick: expected_process_tick_at_commit,
            }
        };

        let execution = if adapter_execution.calls().ptr_eq(&self.guest_calls) {
            ExecutionAdoption::AlreadyShared {
                process: self.guest_calls.shared_handle(),
            }
        } else {
            let process_pristine = self.guest_calls.is_pristine();
            let adapter_pristine = adapter_execution.calls().is_pristine();
            if !process_pristine && !adapter_pristine {
                return Err(MigratedServiceConflict::Execution);
            }
            ExecutionAdoption::Detached {
                process: self.guest_calls.shared_handle(),
                adapter: adapter_execution.calls().shared_handle(),
                process_pristine,
                adapter_pristine,
            }
        };

        Ok(MigratedServiceAdoption { ticks, execution })
    }

    pub(crate) fn commit_migrated_adoption(
        &self,
        plan: MigratedServiceAdoption,
        adapter_tick: &mut SharedProcessTickState,
        adapter_execution: &mut ExecutionMenuViews,
    ) {
        assert!(self.menu_tracking.is_view_of(&self.guest_calls));
        plan.ticks.validate(&self.tick_state, adapter_tick);
        plan.execution
            .validate(&self.guest_calls, adapter_execution);

        plan.ticks.commit(&self.tick_state, adapter_tick);
        plan.execution.commit(adapter_execution);
        assert!(adapter_execution.is_coherent());
    }

    pub(crate) fn cfm(&self) -> &crate::cfm::CfmState {
        &self.cfm
    }

    #[cfg(test)]
    pub(crate) fn cfm_mut(&mut self) -> &mut crate::cfm::CfmState {
        &mut self.cfm
    }

    pub(crate) fn can_install_cfm_seed(&self, seed: &Option<crate::cfm::CfmState>) -> bool {
        seed.as_ref()
            .is_some_and(|seed| self.cfm.is_pristine() || seed.is_pristine())
    }

    pub(crate) fn install_cfm_seed(&mut self, seed: &mut Option<crate::cfm::CfmState>) -> bool {
        if !self.can_install_cfm_seed(seed) {
            return false;
        }
        let seed = seed.take().expect("CFM installation was preflighted");
        if self.cfm.is_pristine() {
            self.cfm = seed;
        }
        true
    }

    pub(crate) fn reset_cfm_for_launch(&mut self) {
        self.cfm = crate::cfm::CfmState::default();
    }

    pub(crate) fn with_memory_and_cfm<R>(
        &mut self,
        f: impl FnOnce(&mut ProcessMemoryManager, &mut crate::cfm::CfmState) -> R,
    ) -> R {
        let mut memory = self.memory_manager.borrow_mut();
        f(&mut memory, &mut self.cfm)
    }

    pub(crate) fn with_file_system(file_system: SharedProcessFileSystem) -> Self {
        Self {
            file_system,
            ..Self::default()
        }
    }

    pub(crate) fn detached_vfs_snapshot(&self) -> SharedProcessFileSystem {
        self.file_system.detached_vfs_snapshot()
    }

    #[cfg(test)]
    pub(crate) fn memory_manager_mut(&self) -> RefMut<'_, ProcessMemoryManager> {
        self.memory_manager.borrow_mut()
    }

    pub(crate) fn attach_classic_memory_bus(&mut self, bus: &mut MacMemoryBus) {
        self.memory_manager
            .borrow_mut()
            .attach_classic_memory_bus(bus);
    }

    /// Return the process-owned classic heap cursor used by launch-time
    /// partition setup. `MacMemoryBus` remains the byte adapter; the cursor
    /// belongs to the process Memory Manager so all attached adapters observe
    /// it immediately. Inside Macintosh: Memory (1992), pp. 2-19--2-21.
    pub(crate) fn classic_heap_bump_ptr(&self) -> u32 {
        self.memory_manager.borrow().classic_heap_bump_ptr()
    }

    /// Reserve the process-owned classic heap's initial zone header.
    pub(crate) fn reserve_classic_heap(&self, size: u32) {
        self.memory_manager.borrow_mut().reserve_classic_heap(size);
    }

    /// Keep a direct-loaded guest span out of future classic allocations while
    /// retaining any usable heap space before that span.
    pub(crate) fn reserve_classic_heap_range(&self, start_addr: u32, end_addr: u32) {
        self.memory_manager
            .borrow_mut()
            .reserve_classic_heap_range(start_addr, end_addr);
    }

    #[cfg(test)]
    pub(crate) fn handle_for_ptr(&self, ptr: u32) -> Option<u32> {
        self.memory_manager.borrow().handle_for_ptr(ptr)
    }

    pub(crate) fn attach_memory_manager(&self, adapter: &mut Option<SharedProcessMemoryManager>) {
        if let Some(attached) = adapter {
            assert!(
                attached.ptr_eq(&self.memory_manager),
                "cannot attach two process Memory Managers"
            );
        } else {
            *adapter = Some(self.memory_manager.clone());
        }
    }

    pub(crate) fn attach_file_system(&self, adapter: &mut SharedProcessFileSystem) {
        adapter.attach_to(&self.file_system);
    }

    #[cfg(test)]
    pub(crate) fn attach_resource_manager(&self, adapter: &mut SharedProcessResourceManager) {
        adapter.attach_to(&self.file_system.resource_manager);
    }

    #[allow(dead_code)]
    pub(crate) fn resource_manager(&self) -> &SharedProcessResourceManager {
        &self.file_system.resource_manager
    }

    pub(crate) fn attach_sound_manager(&self, adapter: &mut SharedProcessSoundManager) {
        adapter.attach_to(&self.sound_manager);
    }

    #[allow(dead_code)]
    pub(crate) fn attach_timer_tasks(&self, adapter: &mut SharedProcessTimerTasks) {
        adapter.attach_to(&self.timer_tasks);
    }

    #[allow(dead_code)]
    pub(crate) fn timer_tasks(&self) -> &SharedProcessTimerTasks {
        &self.timer_tasks
    }

    #[allow(dead_code)]
    pub(crate) fn attach_vbl_tasks(&self, adapter: &mut SharedProcessVblTasks) {
        adapter.attach_to(&self.vbl_tasks);
    }

    #[allow(dead_code)]
    pub(crate) fn vbl_tasks(&self) -> &SharedProcessVblTasks {
        &self.vbl_tasks
    }

    pub(crate) fn attach_callback_tasks(
        &self,
        timer_tasks: &mut SharedProcessTimerTasks,
        vbl_tasks: &mut SharedProcessVblTasks,
        scheduling: &mut SharedProcessCallbackScheduling,
    ) {
        timer_tasks.attach_to(&self.timer_tasks);
        vbl_tasks.attach_to(&self.vbl_tasks);
        scheduling.attach_to(&self.callback_scheduling);
    }

    #[allow(dead_code)]
    pub(crate) fn callback_scheduling(&self) -> &SharedProcessCallbackScheduling {
        &self.callback_scheduling
    }

    pub(crate) fn attach_mixed_mode_m68k_state(
        &self,
        adapter: &mut SharedProcessMixedModeM68kState,
    ) {
        adapter.attach_to(&self.mixed_mode_m68k);
    }

    pub(crate) fn attach_scrap_state(&self, adapter: &mut SharedProcessScrapState) {
        adapter.attach_to(&self.scrap_state);
    }

    pub(crate) fn attach_control_manager(&self, adapter: &mut SharedProcessControlManager) {
        adapter.attach_to(&self.control_manager);
    }

    pub(crate) fn attach_list_manager(&self, adapter: &mut SharedProcessListManager) {
        adapter.attach_to(&self.list_manager);
    }

    pub(crate) fn attach_drag_manager(&self, adapter: &mut SharedProcessDragManager) {
        adapter.attach_to(&self.drag_manager);
    }

    pub(crate) fn attach_collection_manager(&self, adapter: &mut SharedProcessCollectionManager) {
        adapter.attach_to(&self.collection_manager);
    }

    pub(crate) fn attach_text_edit_manager(&self, adapter: &mut SharedProcessTextEditManager) {
        adapter.attach_to(&self.text_edit_manager);
    }

    pub(crate) fn attach_dialog_text(&self, adapter: &mut SharedProcessDialogText) {
        adapter.attach_to(&self.dialog_text);
    }

    #[allow(dead_code)]
    pub(crate) fn dialog_text(&self) -> &SharedProcessDialogText {
        &self.dialog_text
    }

    pub(crate) fn attach_cursor_state(&self, adapter: &mut SharedProcessCursorState) {
        adapter.attach_to(&self.cursor_state);
    }

    /// Attach Color QuickDraw's per-port `GrafVars.rgbOpColor` index. The
    /// ordinary clone path of `SharedProcessValue` remains detached, while
    /// attached 68K and PowerPC adapters observe updates immediately.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn attach_quickdraw_op_colors(
        &self,
        adapter: &mut SharedProcessQuickDrawOpColors,
    ) {
        adapter.attach_to(&self.quickdraw_op_colors);
    }

    #[allow(dead_code)]
    pub(crate) fn quickdraw_op_colors(&self) -> &SharedProcessQuickDrawOpColors {
        &self.quickdraw_op_colors
    }

    /// Attach Color QuickDraw's per-port `GrafVars.rgbHiliteColor` index.
    /// Ordinary clones remain detached while attached 68K and PowerPC
    /// adapters observe updates immediately.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62 and 4-64.
    pub(crate) fn attach_quickdraw_hilite_colors(
        &self,
        adapter: &mut SharedProcessQuickDrawHiliteColors,
    ) {
        adapter.attach_to(&self.quickdraw_hilite_colors);
    }

    #[allow(dead_code)]
    pub(crate) fn quickdraw_hilite_colors(&self) -> &SharedProcessQuickDrawHiliteColors {
        &self.quickdraw_hilite_colors
    }

    /// Attach the process-wide `PixMapHandle` pixel-state registry. Ordinary
    /// adapter clones remain detached; only adapters explicitly attached to
    /// this context observe each other's Lock/Unlock/SetPixelsState changes.
    /// Inside Macintosh: Imaging With QuickDraw (1994), pp. 6-32--6-38.
    pub(crate) fn attach_quickdraw_pixel_states(
        &self,
        adapter: &mut SharedProcessQuickDrawPixelStates,
    ) {
        adapter.attach_to(&self.quickdraw_pixel_states);
    }

    #[allow(dead_code)]
    pub(crate) fn quickdraw_pixel_states(&self) -> &SharedProcessQuickDrawPixelStates {
        &self.quickdraw_pixel_states
    }

    /// Attach a CPU adapter to the process's current QuickDraw port and device.
    ///
    /// `GetPort`/`SetPort` expose one `thePort`, while `GetGWorld`/`SetGWorld`
    /// preserve the associated current graphics device. Imaging With
    /// QuickDraw (1994), pp. 2-41--2-42 and 6-29.
    pub(crate) fn attach_quickdraw_selection(
        &self,
        current_port: &mut SharedProcessGraphicsPort,
        current_device: &mut SharedProcessGraphicsDevice,
    ) {
        current_port.attach_copy_to(&self.current_graphics_port);
        current_device.attach_copy_to(&self.current_graphics_device);
    }

    pub(crate) fn activate_quickdraw_selection(
        &self,
        current_port: &mut SharedProcessGraphicsPort,
        current_device: &mut SharedProcessGraphicsDevice,
    ) {
        current_port.activate_copy_to(&self.current_graphics_port);
        current_device.activate_copy_to(&self.current_graphics_device);
    }

    #[allow(dead_code)]
    pub(crate) fn current_graphics_port(&self) -> &SharedProcessGraphicsPort {
        &self.current_graphics_port
    }

    #[allow(dead_code)]
    pub(crate) fn current_graphics_device(&self) -> &SharedProcessGraphicsDevice {
        &self.current_graphics_device
    }

    /// Attach the error from the last applicable Color QuickDraw or Color
    /// Manager operation. QDError exposes one process result regardless of
    /// which CPU ABI performed the operation. Imaging With QuickDraw (1994),
    /// pp. 4-94--4-95.
    pub(crate) fn attach_quickdraw_error(&self, error: &mut SharedProcessQuickDrawError) {
        error.attach_copy_to(&self.quickdraw_error);
    }

    #[allow(dead_code)]
    pub(crate) fn quickdraw_error(&self) -> &SharedProcessQuickDrawError {
        &self.quickdraw_error
    }

    pub(crate) fn attach_display_color_state(
        &self,
        device_clut: &mut SharedProcessDisplayClut,
        color_manager_clut: &mut SharedProcessDisplayClut,
        display_gamma: &mut SharedProcessDisplayGamma,
    ) {
        device_clut.attach_copy_to(&self.device_clut);
        color_manager_clut.attach_copy_to(&self.color_manager_clut);
        display_gamma.attach_to(&self.display_gamma);
    }

    #[allow(dead_code)]
    pub(crate) fn display_gamma(&self) -> &SharedProcessDisplayGamma {
        &self.display_gamma
    }

    pub(crate) fn attach_event_queue(&self, adapter: &mut SharedProcessEventQueue) {
        // The Operating System Event Manager maintains one FIFO queue for the
        // current process. GetNextEvent removes the first matching event while
        // EventAvail observes it in place. Inside Macintosh Volume I (1985),
        // pp. I-244--I-245 and I-257--I-259; Processes (1994), pp. 2-15--2-16.
        adapter.attach_to(&self.event_queue);
    }

    /// Attach the Window Manager's canonical front-to-back process list.
    ///
    /// WindowRecords remain guest-memory objects, while this list models the
    /// process-wide ordering used by FrontWindow, FindWindow, activation, and
    /// occlusion. Macintosh Toolbox Essentials (1992), pp. 4-64--4-65.
    pub(crate) fn attach_window_list(&self, adapter: &mut SharedProcessWindowList) {
        adapter.attach_to(&self.window_list);
    }

    pub(crate) fn attach_input_state(&self, adapter: &mut SharedProcessInputState) {
        adapter.attach_to(&self.input_state);
    }

    pub(crate) fn note_presentation_settled(&self, settled: bool) {
        self.input_state.note_presentation_settled(settled);
    }

    pub(crate) fn presentation_settled(&self) -> Option<bool> {
        self.input_state.presentation_settled()
    }

    pub(crate) fn attach_classic_file_system(
        &self,
        data_forks: &mut SharedProcessValue<ProcessForkMap>,
        resource_forks: &mut SharedProcessValue<ProcessForkMap>,
    ) {
        data_forks.attach_to(
            &self.file_system.vfs_files.data_forks,
            ProcessForkMap::is_empty,
        );
        resource_forks.attach_to(
            &self.file_system.vfs_resource_files.resource_forks,
            ProcessForkMap::is_empty,
        );
    }

    /// Attach the classic path indexes to the process File Manager.
    ///
    /// Volume records and their negative-reference allocator are attached by
    /// the adapter's process-file-system handle, so this compatibility-index
    /// method deliberately has no parallel volume arguments.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn attach_classic_vfs_catalogue(
        &self,
        directories: &mut SharedProcessValue<ProcessVfsDirectoryRecords>,
        metadata: &mut SharedProcessValue<ProcessVfsMetadataMap>,
        locked_files: &mut SharedProcessValue<HashSet<String>>,
        next_dir_id: &mut SharedProcessValue<u32>,
        next_file_id: &mut SharedProcessValue<u32>,
        next_timestamp: &mut SharedProcessValue<u32>,
        default_dir_id: &mut SharedProcessValue<u32>,
    ) {
        directories.attach_to(&self.file_system.vfs_directories, |directories| {
            process_vfs_directories_are_pristine(directories)
        });
        metadata.attach_to(&self.file_system.classic_vfs_metadata, |map| map.is_empty());
        locked_files.attach_to(&self.file_system.classic_locked_files, HashSet::is_empty);
        next_dir_id.attach_to(&self.file_system.next_vfs_dir_id, |value| {
            matches!(*value, 0 | 16 | 18 | 19)
        });
        next_file_id.attach_to(&self.file_system.classic_next_vfs_file_id, |value| {
            *value == 32
        });
        next_timestamp.attach_to(&self.file_system.classic_next_vfs_timestamp, |value| {
            *value == 1
        });
        default_dir_id.attach_to(&self.file_system.default_dir_id, |value| {
            matches!(*value, 0 | 2)
        });
    }

    /// Install a canonical process-memory allocation and attach a CPU
    /// address-space adapter to it.
    ///
    /// Repeated attachment is allowed for another adapter (or a relaunched
    /// native fragment), but each range must either match an existing region
    /// exactly or remain disjoint from every region already owned here.
    pub(crate) fn attach_memory(
        &mut self,
        base: u32,
        bytes: SharedRamRegion,
        adapter: &mut GuestAddressSpace,
    ) {
        let len = bytes.len();
        let memory_index = self
            .memory
            .iter()
            .position(|memory| memory.base == base && memory.bytes.len() == len)
            .unwrap_or_else(|| {
                let start = u64::from(base);
                let end = start.saturating_add(len as u64);
                assert!(
                    self.memory.iter().all(|memory| {
                        let memory_start = u64::from(memory.base);
                        let memory_end = memory_start.saturating_add(memory.bytes.len() as u64);
                        end <= memory_start || memory_end <= start
                    }),
                    "cannot overlap process memory regions"
                );
                self.memory.push(ProcessMemoryRegion { base, bytes });
                self.memory.len() - 1
            });

        let memory = &self.memory[memory_index];
        // SAFETY: `ProcessContext` and all attached CPU adapters are private
        // children of one runner. Every execution entry point requires an
        // exclusive mutable runner borrow, so adapter access is serialized.
        unsafe {
            adapter.add_shared_region(memory.base, memory.bytes.clone());
        }
    }

    #[cfg(test)]
    pub(crate) fn memory_ranges(&self) -> Vec<(u32, usize)> {
        self.memory
            .iter()
            .map(|memory| (memory.base, memory.bytes.len()))
            .collect()
    }

    pub(crate) fn event_queue(&self) -> &SharedProcessEventQueue {
        &self.event_queue
    }

    pub(crate) fn shared_event_queue(&self) -> &SharedProcessEventQueue {
        &self.event_queue
    }

    pub(crate) fn menu_tracking(&self) -> &SharedProcessMenuTracking {
        &self.menu_tracking
    }

    #[allow(dead_code)]
    pub(crate) fn menu_tracking_snapshot(&self) -> Option<ProcessMenuTrackingState> {
        self.menu_tracking.snapshot()
    }

    #[allow(dead_code)]
    pub(crate) fn with_menu_tracking_ref<R>(
        &self,
        f: impl FnOnce(Option<&ProcessMenuTrackingState>) -> R,
    ) -> R {
        self.menu_tracking.with_ref(f)
    }

    pub(crate) fn set_menu_presentation_tick(&mut self, tick: u32) {
        self.menu_tracking
            .with_tracking_mut(|tracking| tracking.set_flash_tick(tick));
    }

    #[cfg(test)]
    pub(crate) fn with_menu_tracking_mut<R>(
        &self,
        update: impl FnOnce(&mut ProcessMenuTrackingState) -> R,
    ) -> Option<R> {
        self.menu_tracking.with_tracking_mut(update)
    }

    #[cfg(test)]
    pub(crate) fn take_menu_tracking(&mut self) -> Option<ProcessMenuTrackingState> {
        self.menu_tracking.take()
    }

    #[cfg(test)]
    pub(crate) fn set_menu_tracking(&mut self, state: Option<ProcessMenuTrackingState>) {
        self.menu_tracking.set(state);
    }

    #[cfg(test)]
    pub(crate) fn memory_manager_handle(&self) -> &SharedProcessMemoryManager {
        &self.memory_manager
    }

    pub(crate) fn attach_native_menu_selection(&self, adapter: &mut SharedNativeMenuSelection) {
        adapter.attach_to(&self.pending_native_menu_selection);
    }

    pub(crate) fn attach_apple_event_handlers(
        &self,
        adapter: &mut SharedProcessAppleEventHandlers,
    ) {
        adapter.attach_to(&self.apple_event_handlers);
    }

    pub(crate) fn attach_apple_event_launch_state(
        &self,
        adapter: &mut SharedProcessAppleEventLaunchState,
    ) {
        adapter.attach_to(&self.apple_event_launch_state);
    }

    pub(crate) fn attach_apple_event_descriptors(
        &self,
        adapter: &mut SharedProcessAppleEventDescriptors,
    ) {
        adapter.attach_to(&self.apple_event_descriptors);
    }

    #[allow(dead_code)]
    pub(crate) fn apple_event_descriptors(&self) -> &SharedProcessAppleEventDescriptors {
        &self.apple_event_descriptors
    }

    pub(crate) fn reset_apple_event_launch_state_for_launch(
        &self,
        high_level_event_aware: bool,
    ) {
        self.apple_event_launch_state
            .reset_for_launch(high_level_event_aware);
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn classic_heap_range_is_reserved_only_when_reservations_cover_it() {
        let allocator = SharedClassicHeapAllocator::default();
        allocator.reserve_range(0x2000, 0x3000);
        allocator.reserve_range(0x1000, 0x2000);
        allocator.reserve_range(0x5000, 0x6000);
        assert!(allocator.range_is_reserved(0x1000, 0x3000));
        assert!(allocator.range_is_reserved(0x1800, 0x2800));
        assert!(!allocator.range_is_reserved(0x1000, 0x3004));
        assert!(!allocator.range_is_reserved(0x0ffc, 0x2000));
        assert!(!allocator.range_is_reserved(0x2000, 0x6000));
    }
    use super::{ProcessForkBytes, SharedImageRange};
    use std::rc::Rc;

    /// An image that counts reads of its bytes.
    struct CountingImage {
        bytes: Vec<u8>,
        reads: std::cell::Cell<usize>,
    }

    impl AsRef<[u8]> for CountingImage {
        fn as_ref(&self) -> &[u8] {
            self.reads.set(self.reads.get() + 1);
            &self.bytes
        }
    }

    #[test]
    fn views_of_one_image_range_compare_equal_without_reading_it() {
        let image = Rc::new(CountingImage {
            bytes: b"abcdabcd".to_vec(),
            reads: std::cell::Cell::new(0),
        });
        let shared: Rc<dyn AsRef<[u8]>> = image.clone();
        let fork = |start, len| {
            ProcessForkBytes::from(SharedImageRange::new(Rc::clone(&shared), start, len).unwrap())
        };
        let (first, same, later, shorter) = (fork(0, 4), fork(0, 4), fork(4, 4), fork(0, 3));
        let reads = image.reads.get();
        assert!(first == same);
        assert!(first == first.clone());
        assert_eq!(image.reads.get(), reads, "one range compares without reading");

        // Other ranges, and owned bytes, are compared by their bytes.
        assert!(first == later);
        assert!(image.reads.get() > reads, "another range is read");
        assert!(first != shorter);
        assert!(first == ProcessForkBytes::from(b"abcd".to_vec()));
    }

    #[test]
    fn fork_content_hash_tracks_attached_writes_and_detached_snapshots() {
        let fork = super::ProcessForkBytes::from(b"hello".to_vec());
        assert_eq!(fork.content_hash(), 0xa430_d846_80aa_bd0b);
        let mut attached = fork.shared_handle();
        let mut detached = fork.clone();
        let snapshot = fork.resource_snapshot();
        attached.with_mut(|bytes| bytes[0] = b'j');
        assert_eq!(fork.content_hash(), super::ProcessForkBytes::from(b"jello".to_vec()).content_hash());
        assert_eq!(attached.content_hash(), fork.content_hash());
        assert_eq!(detached.content_hash(), 0xa430_d846_80aa_bd0b);
        assert_eq!(snapshot, b"hello");
        detached.with_mut(|bytes| bytes.clear());
        assert_eq!(detached.content_hash(), 0xcbf2_9ce4_8422_2325);
        attached.with_mut(|bytes| *bytes = b"hello".to_vec());
        assert_eq!(fork.content_hash(), 0xa430_d846_80aa_bd0b);
    }

    #[test]
    fn fork_content_hash_is_invalidated_before_a_panicking_write() {
        let mut fork = super::ProcessForkBytes::from(b"hello".to_vec());
        assert_eq!(fork.content_hash(), 0xa430_d846_80aa_bd0b);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fork.with_mut(|bytes| {
                bytes.clear();
                panic!("write interrupted");
            });
        }));
        assert!(result.is_err());
        assert_eq!(fork.content_hash(), 0xcbf2_9ce4_8422_2325);
    }

    #[test]
    fn resource_snapshot_preserves_the_live_image_backing() {
        let image = std::rc::Rc::new(b"abcd".to_vec());
        let range = super::SharedImageRange::new(image, 1, 2).unwrap();
        let fork = super::ProcessForkBytes::from(range);
        let snapshot = fork.resource_snapshot();
        assert!(fork.is_image_backed());
        assert_eq!(snapshot.slice(0..2), b"bc");
    }

    #[test]
    fn resource_snapshots_survive_attached_file_writes_and_detached_clones() {
        let mut fork = super::ProcessForkBytes::from(b"abcdef".to_vec());
        let mut attached = fork.shared_handle();
        let mut detached = fork.clone();
        assert!(!fork.ptr_eq(&detached));
        assert_eq!(fork.as_ptr(), detached.as_ptr());
        let snapshot = fork.resource_snapshot();
        let resource = snapshot.slice(1..5).slice(1..3);
        assert_eq!(resource, b"cd");
        assert_eq!(resource.as_ptr(), fork[2..].as_ptr());
        attached.with_mut(|bytes| { bytes[2] = b'X'; bytes.extend_from_slice(b"ghi"); });
        assert_eq!(fork, b"abXdefghi");
        assert_eq!(attached, b"abXdefghi");
        assert_eq!(detached, b"abcdef");
        assert_eq!(snapshot, b"abcdef");
        assert_eq!(resource, b"cd");
        detached.with_mut(|bytes| bytes.clear());
        fork.with_mut(|bytes| bytes.truncate(1));
        assert_eq!(attached, b"a");
        assert_eq!(resource, b"cd");
        drop(fork);
        drop(attached);
        drop(snapshot);
        assert_eq!(resource, b"cd");
    }

    #[test]
    fn publishing_identical_resource_fork_keeps_shared_resource_backing() {
        let raw = super::ProcessForkBytes::from(b"original".to_vec());
        let snapshot = raw.resource_snapshot();
        let mut files = super::ProcessVfsResourceFileRecords::from(vec![super::ProcessVfsResourceFileRecord {
            path: "App".into(), creator: 0, file_type: 0, finder_flags: 0,
            resource_len: 8, raw_data: Some(raw), map_attrs: 0, dirty: false,
        }]);
        files.update_fork("APP", b"original");
        assert_eq!(files.fork("App").unwrap().as_ptr(), snapshot.as_ptr());
        files.update_fork("APP", b"modified");
        assert_eq!(files.fork("App").unwrap(), b"modified");
        assert_eq!(files[0].raw_data.as_ref().unwrap(), &b"modified".to_vec());
        assert_eq!(snapshot, b"original");
    }

    use super::*;
    use crate::event_queue::QueuedEvent;
    use crate::guest_call::GuestCallTarget;
    use crate::guest_procedure::GuestIsa;
    use crate::memory::{MacMemoryBus, MemoryBus};
    use ppc::PpcMemory;

    fn begin_test_call(calls: &SharedGuestCallStack, entry: u32) {
        assert!(calls.begin_m68k(
            GuestCallTarget {
                isa: GuestIsa::M68k,
                entry,
                rtoc: 0,
            },
            entry.wrapping_add(2),
            0x3000,
        ));
    }

    #[test]
    fn migrated_handles_are_scoped_views_of_the_process_owners() {
        let context = ProcessContext::default();
        let first = context.migrated_handles();
        let second = context.migrated_handles();

        assert!(first.ticks.ptr_eq(&second.ticks));
        assert!(first.execution.ptr_eq(&second.execution));
        assert!(context.menu_tracking.is_view_of(&first.execution));
        first.ticks.set_tick(17);
        begin_test_call(&first.execution, 0x1000);
        assert_eq!(second.ticks.current_tick(), 17);
        assert_eq!(second.execution.len(), 1);
    }

    #[test]
    fn migrated_adoption_accepts_populated_shared_execution_and_tick_sync() {
        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        handles.ticks.set_tick(7);
        begin_test_call(&handles.execution, 0x1000);
        let mut adapter_tick = handles.ticks.shared_handle();
        let mut adapter_execution = ExecutionMenuViews::shared_from(&handles.execution);

        let plan = context
            .preflight_migrated_adoption(&adapter_tick, &adapter_execution, 42)
            .unwrap();
        handles.ticks.set_tick(42);
        context.commit_migrated_adoption(plan, &mut adapter_tick, &mut adapter_execution);

        assert!(adapter_tick.ptr_eq(&handles.ticks));
        assert_eq!(adapter_tick.current_tick(), 42);
        assert!(adapter_execution.calls().ptr_eq(&handles.execution));
        assert!(adapter_execution.is_coherent());
        assert_eq!(adapter_execution.calls().len(), 1);
    }

    #[test]
    fn migrated_adoption_moves_one_detached_execution_menu_and_tick_seed() {
        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        let mut adapter_tick = SharedProcessTickState::from_value(41);
        let mut adapter_execution = ExecutionMenuViews::detached();
        {
            let entry = adapter_execution.enter_test_menu();
            adapter_execution.set_menu_state(Some(
                crate::menu_manager::test_process_menu_tracking(0x1234),
            ));
            drop(entry);
        }

        let plan = context
            .preflight_migrated_adoption(&adapter_tick, &adapter_execution, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut adapter_tick, &mut adapter_execution);

        assert!(adapter_tick.ptr_eq(&handles.ticks));
        assert_eq!(handles.ticks.current_tick(), 41);
        assert!(adapter_execution.calls().ptr_eq(&handles.execution));
        assert!(adapter_execution.is_coherent());
        assert_eq!(
            adapter_execution
                .menu()
                .as_ref()
                .map(|state| state.menu_handle),
            Some(0x1234)
        );
        assert_eq!(
            handles
                .execution
                .menu_tracking_view()
                .as_ref()
                .map(|state| state.menu_handle),
            Some(0x1234)
        );
    }

    #[test]
    fn migrated_adoption_binds_a_pristine_detached_pair_to_populated_process_state() {
        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        handles.ticks.set_tick(23);
        begin_test_call(&handles.execution, 0x1000);
        let mut adapter_tick = SharedProcessTickState::from_value(23);
        let mut adapter_execution = ExecutionMenuViews::detached();

        let plan = context
            .preflight_migrated_adoption(&adapter_tick, &adapter_execution, 23)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut adapter_tick, &mut adapter_execution);

        assert!(adapter_tick.ptr_eq(&handles.ticks));
        assert!(adapter_execution.calls().ptr_eq(&handles.execution));
        assert!(adapter_execution.is_coherent());
        assert_eq!(adapter_execution.calls().len(), 1);
    }

    #[test]
    fn migrated_adoption_conflicts_preserve_both_selected_services() {
        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        handles.ticks.set_tick(41);
        begin_test_call(&handles.execution, 0x1000);
        let adapter_tick = SharedProcessTickState::from_value(42);
        let adapter_execution = ExecutionMenuViews::detached();
        begin_test_call(adapter_execution.calls(), 0x2000);

        assert!(matches!(
            context.preflight_migrated_adoption(&adapter_tick, &adapter_execution, 41),
            Err(MigratedServiceConflict::Ticks)
        ));
        assert_eq!(handles.ticks.current_tick(), 41);
        assert_eq!(adapter_tick.current_tick(), 42);
        assert!(!adapter_tick.ptr_eq(&handles.ticks));
        assert_eq!(handles.execution.len(), 1);
        assert_eq!(adapter_execution.calls().len(), 1);
        assert!(!adapter_execution.calls().ptr_eq(&handles.execution));

        let adapter_tick = SharedProcessTickState::from_value(41);
        assert!(matches!(
            context.preflight_migrated_adoption(&adapter_tick, &adapter_execution, 41),
            Err(MigratedServiceConflict::Execution)
        ));
        assert!(!adapter_tick.ptr_eq(&handles.ticks));
        assert!(!adapter_execution.calls().ptr_eq(&handles.execution));
    }

    #[test]
    fn migrated_adoption_revalidates_all_facts_before_either_service_mutates() {
        use std::panic::{catch_unwind, AssertUnwindSafe};

        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        let mut adapter_tick = SharedProcessTickState::from_value(41);
        let mut adapter_execution = ExecutionMenuViews::detached();
        begin_test_call(adapter_execution.calls(), 0x1000);
        let plan = context
            .preflight_migrated_adoption(&adapter_tick, &adapter_execution, 0)
            .unwrap();
        adapter_tick.set_tick(42);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            context.commit_migrated_adoption(plan, &mut adapter_tick, &mut adapter_execution);
        }))
        .is_err());
        assert_eq!(handles.ticks.current_tick(), 0);
        assert!(handles.execution.is_pristine());
        assert!(!adapter_tick.ptr_eq(&handles.ticks));
        assert!(!adapter_execution.calls().ptr_eq(&handles.execution));

        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        let mut adapter_tick = SharedProcessTickState::from_value(41);
        let mut adapter_execution = ExecutionMenuViews::detached();
        let plan = context
            .preflight_migrated_adoption(&adapter_tick, &adapter_execution, 0)
            .unwrap();
        begin_test_call(adapter_execution.calls(), 0x2000);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            context.commit_migrated_adoption(plan, &mut adapter_tick, &mut adapter_execution);
        }))
        .is_err());
        assert_eq!(handles.ticks.current_tick(), 0);
        assert!(handles.execution.is_pristine());
        assert!(!adapter_tick.ptr_eq(&handles.ticks));
        assert!(!adapter_execution.calls().ptr_eq(&handles.execution));
    }

    #[test]
    fn cfm_seed_installation_moves_one_owner_and_refuses_conflicts() {
        let mut context = ProcessContext::default();
        let mut seed = Some(crate::cfm::CfmState {
            connections: vec![crate::cfm::CfmConnection {
                references: 1,
                container: None,
                sections: Vec::new(),
                id: 7,
                library_name: "seed".into(),
                main_addr: 0x2000,
                init_addr: 0,
                term_addr: 0,
                exports: vec![],
            }],
            library_fragments: vec![crate::cfm::CfmLibraryFragment {
                name: "library".into(),
                bytes: vec![1, 2].into(),
            }],
            next_connection_id: 8,
        });
        let expected = seed.clone().unwrap();
        assert!(context.install_cfm_seed(&mut seed));
        assert!(seed.is_none());
        assert_eq!(context.cfm, expected);
        assert!(!context.install_cfm_seed(&mut seed));
        assert_eq!(context.cfm, expected);
        let mut conflict = Some(expected.clone());
        assert!(!context.install_cfm_seed(&mut conflict));
        assert_eq!(conflict, Some(expected.clone()));
        assert_eq!(context.cfm, expected);
        let mut empty = Some(crate::cfm::CfmState::default());
        assert!(context.install_cfm_seed(&mut empty));
        assert!(empty.is_none());
        assert_eq!(context.cfm, expected);
        context.with_memory_and_cfm(|_, cfm| cfm.next_connection_id = 9);
        assert_eq!(context.cfm.next_connection_id, 9);
        context.reset_cfm_for_launch();
        assert!(context.cfm.is_pristine());
    }

    fn native_heap_state(heap_cursor: u32, heap_limit: u32) -> ProcessNativeHeapState {
        ProcessNativeHeapState {
            heap_base: 0x0300_0000,
            heap_cursor,
            heap_limit,
            last_mem_error: 0,
            heap_maximized: false,
            master_pointer_blocks_requested: 0,
        }
    }

    fn classic_owner_id(allocator: &SharedClassicHeapAllocator) -> Option<usize> {
        allocator.0.borrow().owner_id
    }

    #[test]
    fn process_context_owns_the_memory_mapping_for_cpu_adapters() {
        let mut context = ProcessContext::default();
        let mut bus = MacMemoryBus::new(0x2000);
        bus.write_long(0x100, 0x1234_5678);
        let region = bus.shared_ram_region(0, 0x1000).unwrap();
        let mut native = GuestAddressSpace::new();

        context.attach_memory(0, region, &mut native);

        assert_eq!(context.memory_ranges(), vec![(0, 0x1000)]);
        assert_eq!(native.read_u32_be(0x100), Some(0x1234_5678));
        native.write_u32_be(0x100, 0x89ab_cdef).unwrap();
        assert_eq!(bus.read_long(0x100), 0x89ab_cdef);
    }

    #[test]
    fn process_context_owns_the_classic_heap_allocator() {
        let mut context = ProcessContext::default();
        let mut primary = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut primary);

        let ptr = context
            .memory_manager_mut()
            .new_classic_ptr(&mut primary, 37);
        assert_ne!(ptr, 0);
        assert_eq!(
            context.memory_manager.borrow().classic_allocation_size(ptr),
            Some(37)
        );

        let mut second_adapter = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut second_adapter);
        assert_eq!(second_adapter.get_alloc_size(ptr), Some(37));
        context
            .memory_manager_mut()
            .dispose_process_ptr(&mut second_adapter, ptr);
        assert_eq!(primary.get_alloc_size(ptr), None);
        assert_eq!(
            context.memory_manager.borrow().classic_allocation_size(ptr),
            None
        );

        let recycled = primary.alloc(21);
        assert_eq!(recycled, ptr);
        assert_eq!(second_adapter.get_alloc_size(recycled), Some(21));
    }

    #[test]
    fn detached_classic_heap_allocators_remain_independent() {
        let mut attached = MacMemoryBus::new(8 * 1024 * 1024);
        let mut detached = MacMemoryBus::new(8 * 1024 * 1024);
        let mut context = ProcessContext::default();
        context.attach_classic_memory_bus(&mut attached);

        let attached_ptr = attached.alloc(24);
        let detached_ptr = detached.alloc(24);
        assert_eq!(attached_ptr, detached_ptr);
        attached.free(attached_ptr);

        assert_eq!(
            context
                .memory_manager
                .borrow()
                .classic_allocation_size(attached_ptr),
            None
        );
        assert_eq!(detached.get_alloc_size(detached_ptr), Some(24));
        assert_eq!(attached.alloc(16), attached_ptr);
        assert_eq!(detached.alloc(16), detached_ptr + 24);
        assert_eq!(detached.heap_bump_ptr(), 0x20_0000 + 40);
    }

    #[test]
    fn detached_process_memory_manager_snapshots_classic_allocator_state() {
        let mut context = ProcessContext::default();
        let mut attached_bus = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut attached_bus);
        let manager = context.memory_manager_handle().clone();
        let original_ptr = manager.borrow_mut().new_classic_ptr(&mut attached_bus, 24);
        assert_ne!(original_ptr, 0);

        let detached_manager = manager.detached_clone();
        assert!(!manager.ptr_eq(&detached_manager));
        let mut detached_bus = MacMemoryBus::new(8 * 1024 * 1024);
        detached_manager
            .borrow_mut()
            .attach_classic_memory_bus(&mut detached_bus);
        assert_eq!(
            detached_manager
                .borrow()
                .classic_allocation_size(original_ptr),
            Some(24)
        );

        manager
            .borrow_mut()
            .dispose_process_ptr(&mut attached_bus, original_ptr);
        let attached_reuse = manager.borrow_mut().new_classic_ptr(&mut attached_bus, 16);
        let detached_next = detached_manager
            .borrow_mut()
            .new_classic_ptr(&mut detached_bus, 16);

        assert_eq!(attached_reuse, original_ptr);
        assert_eq!(detached_next, original_ptr + 24);
        assert_eq!(
            manager.borrow().classic_allocation_size(original_ptr),
            Some(16)
        );
        assert_eq!(
            detached_manager
                .borrow()
                .classic_allocation_size(original_ptr),
            Some(24)
        );
    }

    #[test]
    fn detached_process_memory_manager_snapshots_application_heap_limit() {
        const HEAP_BASE: u32 = 0x0300_0000;
        const NATIVE_HEAP_CEILING: u32 = HEAP_BASE + 0x20_000;
        const APPLICATION_HEAP_LIMIT: u32 = HEAP_BASE + 0x10_000;

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE + 0x100,
                heap_limit: NATIVE_HEAP_CEILING,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        manager.set_application_heap_limit(APPLICATION_HEAP_LIMIT);

        let detached = manager.detached_clone();
        assert_eq!(detached.application_heap_limit(0), APPLICATION_HEAP_LIMIT);
        assert_eq!(
            detached.native_heap_state().unwrap().heap_limit,
            NATIVE_HEAP_CEILING,
            "detached application-limit state must not rewrite the native allocator ceiling"
        );

        manager.set_application_heap_limit(HEAP_BASE + 0x18_000);
        manager.restore_native_snapshot(detached);
        assert_eq!(
            manager.application_heap_limit(0),
            APPLICATION_HEAP_LIMIT,
            "transaction restore must roll back the canonical application limit"
        );
        assert_eq!(
            manager.native_heap_state().unwrap().heap_limit,
            NATIVE_HEAP_CEILING
        );
    }

    #[test]
    fn native_attachment_replaces_an_incompatible_prior_application_limit() {
        const HEAP_BASE: u32 = 0x0300_0000;
        const NATIVE_CURSOR: u32 = HEAP_BASE + 0x100;
        const NATIVE_HEAP_CEILING: u32 = HEAP_BASE + 0x2000;
        const NATIVE_APPLICATION_LIMIT: u32 = HEAP_BASE + 0x1000;

        let mut target = ProcessMemoryManager::default();
        // A classic-only process may have established a low-memory limit in
        // its own address range before a native companion is attached.
        target.set_application_heap_limit(HEAP_BASE - 0x100);

        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: NATIVE_CURSOR,
                heap_limit: NATIVE_HEAP_CEILING,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        source.set_application_heap_limit(NATIVE_APPLICATION_LIMIT);

        target.adopt_process_memory_manager(&mut source);

        assert_eq!(
            target.application_heap_limit(0),
            NATIVE_APPLICATION_LIMIT,
            "native attachment must retain an allocation-valid process boundary"
        );
        assert_eq!(source.application_heap_limit(0), 0);
    }

    #[test]
    fn attaching_a_second_populated_classic_allocator_is_rejected_without_mutation() {
        let mut context = ProcessContext::default();
        let mut primary = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut primary);
        let primary_allocator = primary.shared_classic_heap_allocator();
        let primary_owner_before = classic_owner_id(&primary_allocator);
        let primary_ptr = context
            .memory_manager_mut()
            .new_classic_ptr(&mut primary, 24);
        let cursor_before = context.classic_heap_bump_ptr();

        let mut second = MacMemoryBus::new(8 * 1024 * 1024);
        let second_ptr = second.alloc(24);
        let second_allocator = second.shared_classic_heap_allocator();
        let second_owner_before = classic_owner_id(&second_allocator);
        assert_ne!(second_ptr, 0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            context.attach_classic_memory_bus(&mut second);
        }));

        assert!(result.is_err());
        assert_eq!(context.classic_heap_bump_ptr(), cursor_before);
        assert_eq!(
            context
                .memory_manager
                .borrow()
                .classic_allocation_size(primary_ptr),
            Some(24)
        );
        assert_eq!(second.get_alloc_size(second_ptr), Some(24));
        assert_eq!(classic_owner_id(&primary_allocator), primary_owner_before);
        assert_eq!(classic_owner_id(&second_allocator), second_owner_before);
    }

    #[test]
    fn rejected_populated_classic_bus_can_attach_to_a_fresh_process() {
        let mut original_context = ProcessContext::default();
        let mut original_bus = MacMemoryBus::new(8 * 1024 * 1024);
        original_context.attach_classic_memory_bus(&mut original_bus);
        let original_ptr = original_context
            .memory_manager_mut()
            .new_classic_ptr(&mut original_bus, 24);
        let original_allocator = original_bus.shared_classic_heap_allocator();
        let original_owner = classic_owner_id(&original_allocator);

        let mut incoming_bus = MacMemoryBus::new(8 * 1024 * 1024);
        let incoming_ptr = incoming_bus.alloc(32);
        let incoming_allocator = incoming_bus.shared_classic_heap_allocator();
        let incoming_owner = classic_owner_id(&incoming_allocator);
        let incoming_cursor = incoming_bus.heap_bump_ptr();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            original_context.attach_classic_memory_bus(&mut incoming_bus);
        }));

        assert!(result.is_err());
        assert_eq!(classic_owner_id(&original_allocator), original_owner);
        assert_eq!(classic_owner_id(&incoming_allocator), incoming_owner);
        assert_eq!(incoming_bus.heap_bump_ptr(), incoming_cursor);
        assert_eq!(incoming_bus.get_alloc_size(incoming_ptr), Some(32));
        assert_eq!(
            original_context
                .memory_manager
                .borrow()
                .classic_allocation_size(original_ptr),
            Some(24)
        );

        let mut fresh_context = ProcessContext::default();
        fresh_context.attach_classic_memory_bus(&mut incoming_bus);

        assert_eq!(fresh_context.classic_heap_bump_ptr(), incoming_cursor);
        assert_eq!(
            fresh_context
                .memory_manager
                .borrow()
                .classic_allocation_size(incoming_ptr),
            Some(32)
        );
        assert_eq!(incoming_bus.get_alloc_size(incoming_ptr), Some(32));
        assert_ne!(classic_owner_id(&incoming_allocator), incoming_owner);
    }

    #[test]
    fn populated_process_allocator_attaches_a_pristine_bus() {
        let mut context = ProcessContext::default();
        let mut attached_bus = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut attached_bus);
        let ptr = context
            .memory_manager_mut()
            .new_classic_ptr(&mut attached_bus, 24);
        let process_allocator = attached_bus.shared_classic_heap_allocator();
        let process_owner = classic_owner_id(&process_allocator);

        let mut pristine_bus = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut pristine_bus);

        assert!(
            process_allocator.ptr_eq(&pristine_bus.shared_classic_heap_allocator()),
            "successful attachment must share the process allocator"
        );
        assert_eq!(
            classic_owner_id(&pristine_bus.shared_classic_heap_allocator()),
            process_owner
        );
        assert_eq!(pristine_bus.get_alloc_size(ptr), Some(24));
    }

    #[test]
    fn pristine_process_allocator_adopts_the_only_populated_bus() {
        let mut context = ProcessContext::default();
        let mut first_adapter = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut first_adapter);
        let process_allocator = first_adapter.shared_classic_heap_allocator();
        let process_owner = classic_owner_id(&process_allocator);

        let mut populated = MacMemoryBus::new(8 * 1024 * 1024);
        let ptr = populated.alloc(24);
        assert_ne!(ptr, 0);

        context.attach_classic_memory_bus(&mut populated);

        assert_eq!(
            context.memory_manager.borrow().classic_allocation_size(ptr),
            Some(24)
        );
        assert!(
            process_allocator.ptr_eq(&populated.shared_classic_heap_allocator()),
            "successful adoption must retain the process allocator identity"
        );
        assert_eq!(
            classic_owner_id(&populated.shared_classic_heap_allocator()),
            process_owner
        );
        assert_eq!(first_adapter.get_alloc_size(ptr), Some(24));
        context
            .memory_manager_mut()
            .dispose_process_ptr(&mut first_adapter, ptr);
        assert_eq!(populated.get_alloc_size(ptr), None);
    }

    #[test]
    fn process_owned_reservations_are_visible_to_every_attached_bus() {
        let mut context = ProcessContext::default();
        let mut first = MacMemoryBus::new(8 * 1024 * 1024);
        let mut second = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut first);
        context.attach_classic_memory_bus(&mut second);
        context.reserve_classic_heap_range(0x20_0040, 0x20_0080);

        assert_eq!(second.alloc(64), 0x20_0000);
        assert_eq!(first.alloc(4), 0x20_0080);
    }

    #[test]
    fn classic_ptr_resize_retains_reused_bucket_capacity() {
        let mut context = ProcessContext::default();
        let mut bus = MacMemoryBus::new(8 * 1024 * 1024);
        context.attach_classic_memory_bus(&mut bus);

        let original = context.memory_manager_mut().new_classic_ptr(&mut bus, 64);
        let fixed_after = context.memory_manager_mut().new_classic_ptr(&mut bus, 8);
        assert_eq!(fixed_after, original + 64);
        context
            .memory_manager_mut()
            .dispose_process_ptr(&mut bus, original);
        let reused = context.memory_manager_mut().new_classic_ptr(&mut bus, 16);
        assert_eq!(reused, original);
        let cursor = context.classic_heap_bump_ptr();
        let detached = context.memory_manager_mut().detached_clone();

        assert_eq!(
            context
                .memory_manager_mut()
                .set_process_ptr_size(&mut bus, reused, 48),
            ProcessMemoryManager::NO_ERR
        );
        assert_eq!(context.classic_heap_bump_ptr(), cursor);
        assert_eq!(
            context
                .memory_manager
                .borrow()
                .classic_allocation_size(reused),
            Some(48)
        );
        assert_eq!(detached.classic_allocation_size(reused), Some(16));

        assert_eq!(
            context
                .memory_manager_mut()
                .set_process_ptr_size(&mut bus, reused, 65),
            ProcessMemoryManager::MEM_FULL_ERR
        );
        assert_eq!(context.classic_heap_bump_ptr(), cursor);
        assert_eq!(
            context
                .memory_manager
                .borrow()
                .classic_allocation_size(reused),
            Some(48)
        );
    }

    #[test]
    fn failed_classic_handle_master_pointer_allocation_rolls_back_data() {
        let mut context = ProcessContext::default();
        let mut bus = MacMemoryBus::new(0x29_0008);
        context.attach_classic_memory_bus(&mut bus);

        assert_eq!(
            context.memory_manager_mut().new_classic_handle(&mut bus, 4),
            Err(ProcessMemoryManager::MEM_FULL_ERR)
        );
        assert_eq!(context.classic_heap_bump_ptr(), 0x20_0004);
        assert_eq!(bus.get_alloc_size(0x20_0000), None);
        assert_eq!(
            context.memory_manager_mut().new_classic_ptr(&mut bus, 4),
            0x20_0000
        );
    }

    #[test]
    fn classic_allocator_cannot_be_owned_by_two_processes() {
        let mut first_context = ProcessContext::default();
        let mut bus = MacMemoryBus::new(8 * 1024 * 1024);
        first_context.attach_classic_memory_bus(&mut bus);
        let ptr = first_context
            .memory_manager_mut()
            .new_classic_ptr(&mut bus, 24);

        let mut second_context = ProcessContext::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            second_context.attach_classic_memory_bus(&mut bus);
        }));

        assert!(result.is_err());
        assert_eq!(
            first_context
                .memory_manager
                .borrow()
                .classic_allocation_size(ptr),
            Some(24)
        );
        assert_eq!(bus.get_alloc_size(ptr), Some(24));
        assert!(second_context
            .memory_manager
            .borrow()
            .classic_allocator
            .is_none());
    }

    #[test]
    fn process_context_owns_multiple_regions_and_clones_detach_from_all_of_them() {
        let mut context = ProcessContext::default();
        let mut bus = MacMemoryBus::new(0x5000);
        bus.write_long(0x100, 0x1122_3344);
        bus.write_long(0x3100, 0x5566_7788);
        let low = bus.shared_ram_region(0, 0x1000).unwrap();
        let high = bus.shared_ram_region(0x3000, 0x1000).unwrap();
        let mut native = GuestAddressSpace::new();

        context.attach_memory(0, low, &mut native);
        context.attach_memory(0x3000, high, &mut native);
        assert_eq!(context.memory_ranges(), vec![(0, 0x1000), (0x3000, 0x1000)]);

        let mut detached = native.clone();
        native.write_u32_be(0x100, 0x99aa_bbcc).unwrap();
        native.write_u32_be(0x3100, 0xddee_ff00).unwrap();
        assert_eq!(bus.read_long(0x100), 0x99aa_bbcc);
        assert_eq!(bus.read_long(0x3100), 0xddee_ff00);
        assert_eq!(detached.read_u32_be(0x100), Some(0x1122_3344));
        assert_eq!(detached.read_u32_be(0x3100), Some(0x5566_7788));

        detached.write_u32_be(0x100, 0x0102_0304).unwrap();
        detached.write_u32_be(0x3100, 0x0506_0708).unwrap();
        assert_eq!(bus.read_long(0x100), 0x99aa_bbcc);
        assert_eq!(bus.read_long(0x3100), 0xddee_ff00);
    }

    #[test]
    fn process_context_owns_canonical_event_queue() {
        let context = ProcessContext::default();
        assert!(context.event_queue().is_empty());
        context.shared_event_queue().push_back(QueuedEvent {
            what: 1,
            message: 0x1234,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0,
        });
        assert_eq!(context.event_queue().len(), 1);
        assert_eq!(context.event_queue().front().unwrap().message, 0x1234);
    }

    #[test]
    fn process_context_owns_canonical_menu_tracking() {
        let mut context = ProcessContext::default();
        assert!(context.menu_tracking().is_none());

        let tracking = crate::menu_manager::test_process_menu_tracking(0x0012_3456);
        context.set_menu_tracking(Some(tracking));
        assert_eq!(
            context.menu_tracking().map(|t| t.menu_handle),
            Some(0x0012_3456)
        );

        context.with_menu_tracking_mut(|tracking| tracking.highlighted_item = 3);
        assert_eq!(
            context
                .menu_tracking()
                .map(|t| (t.menu_handle, t.highlighted_item)),
            Some((0x0012_3456, 3))
        );

        let taken = context.take_menu_tracking();
        assert_eq!(taken.map(|t| t.menu_handle), Some(0x0012_3456));
        assert!(context.menu_tracking().is_none());

        context.shared_event_queue().push_back(QueuedEvent {
            what: 2,
            message: 0x5678,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        });
        context.set_menu_tracking(Some(crate::menu_manager::test_process_menu_tracking(
            0x0065_4321,
        )));
        assert_eq!(context.event_queue().len(), 1);
        assert_eq!(
            context.menu_tracking().map(|t| t.menu_handle),
            Some(0x0065_4321)
        );
    }

    #[test]
    fn adapters_transfer_pending_state_and_share_one_process_owner() {
        let context = ProcessContext::default();

        let mut classic_selection = SharedNativeMenuSelection::default();
        assert!(classic_selection.stage((128, 2)));
        let mut native_selection = SharedNativeMenuSelection::default();
        context.attach_native_menu_selection(&mut classic_selection);
        context.attach_native_menu_selection(&mut native_selection);
        assert_eq!(native_selection.take(), Some((128, 2)));
        assert!(classic_selection.is_none());

        let mut classic_execution = ExecutionMenuViews::detached();
        classic_execution.calls().begin_m68k(
            GuestCallTarget {
                isa: GuestIsa::M68k,
                entry: 0x1000,
                rtoc: 0,
            },
            0x2000,
            0x3000,
        );
        let mut classic_tick = SharedProcessTickState::default();
        let plan = context
            .preflight_migrated_adoption(&classic_tick, &classic_execution, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut classic_tick, &mut classic_execution);
        let mut native_tick = SharedProcessTickState::default();
        let mut native_execution = ExecutionMenuViews::detached();
        let plan = context
            .preflight_migrated_adoption(&native_tick, &native_execution, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut native_tick, &mut native_execution);
        assert_eq!(native_execution.calls().len(), 1);
        assert!(native_execution.calls().complete_m68k(0x2002, 0x3000));
        assert!(classic_execution.calls().is_empty());
    }

    #[test]
    fn mixed_mode_state_shares_as_one_pair_and_detaches_with_clone() {
        let context = ProcessContext::default();
        let mut first = SharedProcessMixedModeM68kState::default();
        let mut second = SharedProcessMixedModeM68kState::default();

        context.attach_mixed_mode_m68k_state(&mut first);
        first.set_storage(0x1000, 0x20_0000);
        context.attach_mixed_mode_m68k_state(&mut second);

        assert!(first.ptr_eq(&second));
        assert_eq!(second.storage_pair(), (0x1000, 0x20_0000));

        let detached = first.clone();
        detached.set_storage(0x3000, 0x30_0000);
        assert!(!first.ptr_eq(&detached));
        assert_eq!(first.storage_pair(), (0x1000, 0x20_0000));
    }

    #[test]
    fn adopting_two_active_menu_continuations_is_always_rejected() {
        let mut context = ProcessContext::default();
        context.set_menu_tracking(Some(crate::menu_manager::test_process_menu_tracking(
            0x1000,
        )));
        let adapter_tick = SharedProcessTickState::default();
        let mut adapter_execution = ExecutionMenuViews::detached();
        let _entry = adapter_execution.enter_test_menu();
        adapter_execution.set_menu_state(Some(
            crate::menu_manager::test_process_menu_tracking(0x2000),
        ));
        assert!(matches!(
            context.preflight_migrated_adoption(&adapter_tick, &adapter_execution, 0),
            Err(MigratedServiceConflict::Execution)
        ));
        assert_eq!(context.menu_tracking().unwrap().menu_handle, 0x1000);
        assert_eq!(
            adapter_execution.menu().as_ref().unwrap().menu_handle,
            0x2000
        );
    }

    #[test]
    #[should_panic(expected = "cannot attach two pending native menu selections")]
    fn attaching_two_pending_native_selections_is_always_rejected() {
        let context = ProcessContext::default();
        let mut first = SharedNativeMenuSelection::default();
        let mut second = SharedNativeMenuSelection::default();
        first.stage((128, 1));
        second.stage((129, 2));
        context.attach_native_menu_selection(&mut first);
        context.attach_native_menu_selection(&mut second);
    }

    #[test]
    fn attaching_two_active_guest_call_stacks_is_always_rejected() {
        fn begin_call(calls: &SharedGuestCallStack, entry: u32) {
            calls.begin_m68k(
                GuestCallTarget {
                    isa: GuestIsa::M68k,
                    entry,
                    rtoc: 0,
                },
                entry + 2,
                0x3000,
            );
        }

        let context = ProcessContext::default();
        let handles = context.migrated_handles();
        begin_call(&handles.execution, 0x1000);
        let adapter_tick = SharedProcessTickState::default();
        let adapter_execution = ExecutionMenuViews::detached();
        begin_call(adapter_execution.calls(), 0x2000);
        assert!(matches!(
            context.preflight_migrated_adoption(&adapter_tick, &adapter_execution, 0),
            Err(MigratedServiceConflict::Execution)
        ));
        assert_eq!(handles.execution.len(), 1);
        assert_eq!(adapter_execution.calls().len(), 1);
    }

    #[test]
    fn native_heap_operations_update_canonical_state_directly() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: ProcessMemoryManager::NO_ERR,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );

        manager.maximize_native_heap();
        manager.request_native_master_pointers();
        manager.set_native_mem_error(ProcessMemoryManager::PARAM_ERR);
        let mut memory = GuestAddressSpace::new();
        memory.add_region(HEAP_BASE, vec![0; 0x1000]);
        assert_eq!(
            manager.reserve_native_bytes(&mut memory, 0x20, true),
            HEAP_BASE
        );

        let heap = manager.native_heap_state().unwrap();
        assert_eq!(heap.heap_cursor, HEAP_BASE + 0x20);
        assert_eq!(heap.last_mem_error, ProcessMemoryManager::PARAM_ERR);
        assert!(heap.heap_maximized);
        assert_eq!(heap.master_pointer_blocks_requested, 1);
    }

    #[test]
    fn native_allocator_attachment_transfers_the_populated_owner() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut target = ProcessMemoryManager::default();
        target.publish_native_allocator(
            native_heap_state(HEAP_BASE, HEAP_BASE + 0x1000),
            &[],
            &[],
            &[],
        );
        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(
            native_heap_state(HEAP_BASE + 0x80, HEAP_BASE + 0x2000),
            &[],
            &[],
            &[],
        );
        source.mutate_native_allocator(|allocator| {
            allocator.heap.heap_cursor += 0x20;
            allocator.ptrs.push(ProcessPtrRecord {
                ptr: HEAP_BASE + 0x80,
                size: 0x20,
            });
        });
        let expected = source.native_allocator_snapshot();

        target.adopt_process_memory_manager(&mut source);

        assert_eq!(target.native_allocator_snapshot(), expected);
        assert!(!source.has_native_allocator());
        assert!(source.native_handle_records().is_empty());
    }

    #[test]
    fn native_allocator_attachment_retains_a_populated_target() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut target = ProcessMemoryManager::default();
        target.publish_native_allocator(
            native_heap_state(HEAP_BASE, HEAP_BASE + 0x2000),
            &[],
            &[],
            &[],
        );
        target.mutate_native_allocator(|allocator| {
            allocator.heap.heap_limit -= 0x100;
            allocator.heap.last_mem_error = ProcessMemoryManager::PARAM_ERR;
        });
        let expected = target.native_allocator_snapshot();
        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(
            native_heap_state(HEAP_BASE + 0x80, HEAP_BASE + 0x3000),
            &[],
            &[],
            &[],
        );

        target.adopt_process_memory_manager(&mut source);

        assert_eq!(target.native_allocator_snapshot(), expected);
        assert!(!source.has_native_allocator());
    }

    #[test]
    fn native_allocator_attachment_moves_a_pristine_source_into_an_empty_target() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut target = ProcessMemoryManager::default();
        let mut source = ProcessMemoryManager::default();
        let heap = native_heap_state(HEAP_BASE + 0x80, HEAP_BASE + 0x2000);
        source.publish_native_allocator(heap, &[], &[], &[]);

        target.adopt_process_memory_manager(&mut source);

        assert_eq!(target.native_heap_state(), Some(heap));
        assert!(!source.has_native_allocator());
    }

    #[test]
    fn native_allocator_attachment_retains_the_target_when_both_are_pristine() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let target_heap = native_heap_state(HEAP_BASE, HEAP_BASE + 0x1000);
        let source_heap = native_heap_state(HEAP_BASE + 0x80, HEAP_BASE + 0x2000);
        let mut target = ProcessMemoryManager::default();
        target.publish_native_allocator(target_heap, &[], &[], &[]);
        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(source_heap, &[], &[], &[]);

        target.adopt_process_memory_manager(&mut source);

        assert_eq!(target.native_heap_state(), Some(target_heap));
        assert!(!source.has_native_allocator());
    }

    #[test]
    fn native_allocator_attachment_rejects_two_populated_owners_atomically() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let first_record = ProcessHandleRecord {
            handle: HEAP_BASE,
            ptr: HEAP_BASE + 0x20,
            size: 16,
            capacity: 16,
        };
        let second_record = ProcessHandleRecord {
            handle: HEAP_BASE + 0x40,
            ptr: HEAP_BASE + 0x60,
            size: 32,
            capacity: 32,
        };
        let mut target = ProcessMemoryManager::default();
        target.publish_native_allocator(
            native_heap_state(HEAP_BASE, HEAP_BASE + 0x2000),
            &[],
            &[],
            &[],
        );
        target.register_native_handle_records([(first_record, 0x80)]);
        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(
            native_heap_state(HEAP_BASE + 0x100, HEAP_BASE + 0x3000),
            &[],
            &[],
            &[],
        );
        source.register_native_handle_records([(second_record, 0x40)]);
        let target_allocator = target.native_allocator_snapshot();
        let source_allocator = source.native_allocator_snapshot();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            target.adopt_process_memory_manager(&mut source);
        }));

        assert!(result.is_err());
        assert_eq!(target.native_allocator_snapshot(), target_allocator);
        assert_eq!(source.native_allocator_snapshot(), source_allocator);
        assert_eq!(target.native_allocation(first_record.handle), Some(first_record));
        assert_eq!(source.native_allocation(second_record.handle), Some(second_record));
        assert_eq!(target.handle_for_ptr(first_record.ptr), Some(first_record.handle));
        assert_eq!(source.handle_for_ptr(second_record.ptr), Some(second_record.handle));
        assert_eq!(target.state_for_handle(first_record.handle), Some(0x80));
        assert_eq!(source.state_for_handle(second_record.handle), Some(0x40));
    }

    #[test]
    fn process_memory_manager_handoff_preflights_classic_metadata_before_native_transfer() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut target = ProcessMemoryManager::default();
        target.publish_native_allocator(
            native_heap_state(HEAP_BASE, HEAP_BASE + 0x2000),
            &[],
            &[],
            &[],
        );
        let mut target_bus = MacMemoryBus::new(8 * 1024 * 1024);
        target.attach_classic_memory_bus(&mut target_bus);
        let target_ptr = target.new_classic_ptr(&mut target_bus, 16);

        let mut source = ProcessMemoryManager::default();
        source.publish_native_allocator(
            native_heap_state(HEAP_BASE, HEAP_BASE + 0x2000),
            &[],
            &[],
            &[],
        );
        source.mutate_native_allocator(|allocator| allocator.heap.heap_cursor += 0x20);
        let mut source_bus = MacMemoryBus::new(8 * 1024 * 1024);
        source.attach_classic_memory_bus(&mut source_bus);
        let source_ptr = source.new_classic_ptr(&mut source_bus, 32);
        let target_allocator = target.native_allocator_snapshot();
        let source_allocator = source.native_allocator_snapshot();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            target.adopt_process_memory_manager(&mut source);
        }));

        assert!(result.is_err());
        assert_eq!(target.native_allocator_snapshot(), target_allocator);
        assert_eq!(source.native_allocator_snapshot(), source_allocator);
        assert_eq!(target.classic_allocation_size(target_ptr), Some(16));
        assert_eq!(source.classic_allocation_size(source_ptr), Some(32));
        assert_ne!(target.new_classic_ptr(&mut target_bus, 8), 0);
        assert_ne!(source.new_classic_ptr(&mut source_bus, 8), 0);
    }

    #[test]
    fn process_memory_manager_relocates_native_handle_immediately_through_68k_bus() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let old_ptr = HEAP_BASE + 0x10;
        let heap_cursor = HEAP_BASE + 0x40;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        native.write_u32_be(handle, old_ptr).unwrap();
        native.write_bytes(old_ptr, b"original").unwrap();

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        manager.register_native_handle_records([(
            ProcessHandleRecord {
                handle,
                ptr: old_ptr,
                size: 8,
                capacity: 16,
            },
            0,
        )]);

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        let replacement = vec![0x5a; 48];
        let relocated = manager
            .replace_native_handle_bytes(&mut bus, handle, old_ptr, &replacement)
            .unwrap();

        assert_eq!(relocated, (old_ptr, heap_cursor));
        assert_eq!(bus.read_long(handle), heap_cursor);
        assert_eq!(bus.read_bytes(heap_cursor, replacement.len()), replacement);
        assert_eq!(
            manager.native_allocation(handle),
            Some(ProcessHandleRecord {
                handle,
                ptr: heap_cursor,
                size: 48,
                capacity: 48,
            })
        );
        assert_eq!(
            manager
                .native_allocator_update()
                .map(|allocator| allocator.heap.heap_cursor),
            Some(heap_cursor + 48)
        );
    }

    #[test]
    fn process_handle_resize_updates_native_allocation_through_68k_bus() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let old_ptr = HEAP_BASE + 0x10;
        let heap_cursor = HEAP_BASE + 0x40;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        native.write_u32_be(handle, old_ptr).unwrap();
        native.write_bytes(old_ptr, b"original").unwrap();

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        manager.register_native_handle_records([(
            ProcessHandleRecord {
                handle,
                ptr: old_ptr,
                size: 8,
                capacity: 16,
            },
            0,
        )]);

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        manager.attach_classic_memory_bus(&mut bus);

        assert_eq!(
            manager.set_process_handle_size(&mut bus, handle, 48),
            ProcessMemoryManager::NO_ERR
        );
        assert_eq!(bus.read_long(handle), heap_cursor);
        assert_eq!(bus.read_bytes(heap_cursor, 8), b"original");
        assert_eq!(bus.read_bytes(heap_cursor + 8, 40), vec![0; 40]);
        assert_eq!(
            manager.native_allocation(handle),
            Some(ProcessHandleRecord {
                handle,
                ptr: heap_cursor,
                size: 48,
                capacity: 48,
            })
        );
        assert_eq!(manager.recover_handle(heap_cursor), Some(handle));
        assert_eq!(manager.recover_handle(old_ptr), None);
    }

    #[test]
    fn process_handle_disposal_is_atomic_when_native_master_pointer_is_readonly() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let ptr = HEAP_BASE + 0x20;
        let record = ProcessHandleRecord {
            handle,
            ptr,
            size: 8,
            capacity: 16,
        };
        let mut native = GuestAddressSpace::new();
        native.add_readonly_region(handle, ptr.to_be_bytes().to_vec());
        native.add_region(ptr, b"original".to_vec());

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE + 0x100,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        manager.register_native_handle_records([(record, 0xE0)]);

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        manager.attach_classic_memory_bus(&mut bus);

        assert_eq!(
            manager.dispose_process_handle(&mut bus, handle, true),
            Err(ProcessMemoryManager::NIL_HANDLE_ERR)
        );
        assert_eq!(bus.read_long(handle), ptr);
        assert_eq!(manager.native_allocation(handle), Some(record));
        assert_eq!(manager.recover_handle(ptr), Some(handle));
        assert_eq!(manager.state_for_handle(handle), Some(0xE0));
        assert!(manager
            .native_allocator()
            .is_some_and(|allocator| allocator.free_handle_blocks.is_empty()));
        assert_eq!(
            manager
                .native_allocator_update()
                .map(|allocator| allocator.heap.last_mem_error),
            Some(ProcessMemoryManager::NIL_HANDLE_ERR)
        );
    }

    #[test]
    fn process_memory_manager_preserves_native_handle_when_growth_exhausts_heap() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let old_ptr = HEAP_BASE + 0x10;
        let heap_cursor = HEAP_BASE + 0x40;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x100]);
        native.write_u32_be(handle, old_ptr).unwrap();
        native.write_bytes(old_ptr, b"original").unwrap();

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor,
                heap_limit: heap_cursor,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let original = ProcessHandleRecord {
            handle,
            ptr: old_ptr,
            size: 8,
            capacity: 16,
        };
        manager.register_native_handle_records([(original, 0)]);

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        assert_eq!(
            manager.replace_native_handle_bytes(&mut bus, handle, old_ptr, &[0x5a; 48]),
            Err(ProcessMemoryManager::MEM_FULL_ERR)
        );
        assert_eq!(bus.read_long(handle), old_ptr);
        assert_eq!(bus.read_bytes(old_ptr, 8), b"original");
        assert_eq!(manager.native_allocation(handle), Some(original));
        assert_eq!(
            manager
                .native_allocator_update()
                .map(|allocator| allocator.heap.last_mem_error),
            Some(ProcessMemoryManager::MEM_FULL_ERR)
        );
    }

    #[test]
    fn process_handle_reallocation_failure_preserves_native_process_state() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let old_ptr = HEAP_BASE + 0x10;
        let heap_cursor = HEAP_BASE + 0x40;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x100]);
        native.write_u32_be(handle, old_ptr).unwrap();
        native.write_bytes(old_ptr, b"original").unwrap();

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor,
                heap_limit: heap_cursor,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let original = ProcessHandleRecord {
            handle,
            ptr: old_ptr,
            size: 8,
            capacity: 16,
        };
        manager.register_native_handle_records([(original, 0xE0)]);

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        manager.attach_classic_memory_bus(&mut bus);

        assert_eq!(
            manager.reallocate_process_handle(&mut bus, handle, 32),
            Err(ProcessMemoryManager::MEM_FULL_ERR)
        );
        assert_eq!(bus.read_long(handle), old_ptr);
        assert_eq!(bus.read_bytes(old_ptr, 8), b"original");
        assert_eq!(manager.native_allocation(handle), Some(original));
        assert_eq!(manager.recover_handle(old_ptr), Some(handle));
        assert_eq!(manager.state_for_handle(handle), Some(0xE0));
        assert_eq!(
            manager
                .native_allocator_update()
                .map(|allocator| allocator.heap.last_mem_error),
            Some(ProcessMemoryManager::MEM_FULL_ERR)
        );
    }

    #[test]
    fn native_empty_handle_is_atomic_and_reallocates_through_classic_bus() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let handle = HEAP_BASE;
        let old_ptr = HEAP_BASE + 0x20;
        let heap_cursor = HEAP_BASE + 0x100;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        native.write_u32_be(handle, old_ptr).unwrap();
        native.write_bytes(old_ptr, b"process-owned").unwrap();

        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let original = ProcessHandleRecord {
            handle,
            ptr: old_ptr,
            size: 13,
            capacity: 64,
        };
        manager.register_native_handle_records([(original, 0xE0)]);

        assert_eq!(
            manager.empty_native_handle(&mut native, handle),
            ProcessMemoryManager::MEM_PUR_ERR
        );
        assert_eq!(native.read_u32_be(handle), Some(old_ptr));
        assert_eq!(manager.native_allocation(handle), Some(original));
        assert_eq!(manager.state_for_handle(handle), Some(0xE0));

        manager.set_state_for_handle(handle, 0x60);
        assert_eq!(
            manager.empty_native_handle(&mut native, handle),
            ProcessMemoryManager::NO_ERR
        );
        assert_eq!(native.read_u32_be(handle), Some(0));
        assert_eq!(
            manager.native_allocation(handle),
            Some(ProcessHandleRecord {
                handle,
                ptr: 0,
                size: 0,
                capacity: 0,
            })
        );
        assert_eq!(manager.recover_handle(old_ptr), None);
        assert_eq!(manager.state_for_handle(handle), Some(0x60));
        assert_eq!(
            manager
                .native_allocator()
                .and_then(|allocator| allocator.free_ptr_blocks.last())
                .copied(),
            Some(ProcessPtrRecord {
                ptr: old_ptr,
                size: 64,
            })
        );

        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);
        manager.attach_classic_memory_bus(&mut bus);
        assert_eq!(
            manager.reallocate_process_handle(&mut bus, handle, 17),
            Ok((0, old_ptr))
        );
        assert_eq!(bus.read_long(handle), old_ptr);
        assert_eq!(bus.read_bytes(old_ptr, 17), vec![0xA5; 17]);
        assert_eq!(manager.recover_handle(old_ptr), Some(handle));
        assert_eq!(manager.state_for_handle(handle), Some(0x20));
        // The 64-byte block serves the 32-byte request and keeps its tail free.
        assert_eq!(
            manager
                .native_allocator()
                .map(|allocator| allocator.free_ptr_blocks.clone()),
            Some(vec![ProcessPtrRecord {
                ptr: old_ptr + 32,
                size: 32,
            }])
        );
    }

    #[test]
    fn process_memory_manager_allocates_native_ptrs_around_readonly_mappings() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_readonly_region(HEAP_BASE, vec![0xcc; 0x30]);
        native
            .add_readonly_allocation_exclusion(HEAP_BASE, 0x30)
            .unwrap();
        native.add_region(HEAP_BASE + 0x30, vec![0x5a; 0x100]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x130,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );

        let ptr = manager.new_native_ptr(&mut native, 20, true);

        assert_eq!(ptr, HEAP_BASE + 0x30);
        assert_eq!(native.read_u8(HEAP_BASE), Some(0xcc));
        assert!((0..32).all(|offset| native.read_u8(ptr + offset) == Some(0)));
        assert_eq!(
            manager
                .native_allocator()
                .map(|allocator| allocator.ptrs.as_slice()),
            Some([ProcessPtrRecord { ptr, size: 20 }].as_slice())
        );
        assert_eq!(manager.native_ptr_size(ptr), 20);
        assert_eq!(
            manager.dispose_native_ptr(ptr),
            Some(ProcessPtrRecord { ptr, size: 20 })
        );
        let allocator = manager.native_allocator().unwrap();
        assert!(allocator.ptrs.is_empty());
        // The block returns to the heap tail, which stays above the mapping.
        assert!(allocator.free_ptr_blocks.is_empty());
        assert_eq!(allocator.heap.heap_cursor, ptr);
    }

    #[test]
    fn native_handle_copy_rejects_readonly_heap_storage_before_commit() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_readonly_region(HEAP_BASE, vec![0xcc; 0x100]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x100,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );

        assert_eq!(
            manager.copy_bytes_to_new_native_handle(&mut native, b"copy"),
            0
        );
        assert_eq!(native.read_u8(HEAP_BASE), Some(0xcc));
        assert!(manager.native_handle_records().is_empty());
        let allocator = manager.native_allocator().unwrap();
        assert_eq!(allocator.heap.heap_cursor, HEAP_BASE);
        assert!(allocator.free_ptr_blocks.is_empty());
        assert!(allocator.free_handle_blocks.is_empty());
        assert_eq!(
            allocator.heap.last_mem_error,
            ProcessMemoryManager::MEM_FULL_ERR
        );
    }

    #[test]
    fn process_memory_manager_merges_adjacent_free_native_ptrs() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x100]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x100,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let first = manager.new_native_ptr(&mut native, 16, false);
        let second = manager.new_native_ptr(&mut native, 32, false);
        let third = manager.new_native_ptr(&mut native, 16, false);
        let _pinned = manager.new_native_ptr(&mut native, 16, false);
        let cursor = manager.native_heap_state().unwrap().heap_cursor;

        // Freeing out of order still leaves one 64-byte block.
        manager.dispose_native_ptr(third);
        manager.dispose_native_ptr(first);
        manager.dispose_native_ptr(second);
        assert_eq!(
            manager.native_allocator().unwrap().free_ptr_blocks,
            vec![ProcessPtrRecord {
                ptr: first,
                size: 64,
            }]
        );

        // A request larger than any single freed block reuses the merged
        // block instead of growing the heap, and its tail stays free.
        assert_eq!(manager.new_native_ptr(&mut native, 40, false), first);
        assert_eq!(manager.native_heap_state().unwrap().heap_cursor, cursor);
        assert_eq!(
            manager.native_allocator().unwrap().free_ptr_blocks,
            vec![ProcessPtrRecord {
                ptr: first + 48,
                size: 16,
            }]
        );
    }

    #[test]
    fn process_memory_manager_reuses_disposed_native_handle_data_for_ptrs() {
        // Deimos Rising reads a level image into a large handle, disposes
        // it, then allocates the level's GWorld pixels with NewPtr. Handle
        // and pointer blocks share one heap, so the freed data must serve
        // the pointer. Inside Macintosh: Memory (1992), pp. 1-18--1-20.
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x100]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x100,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let handle = manager.new_native_handle(&mut native, 64, false);
        let data = manager.native_allocation(handle).unwrap().ptr;
        let neighbour = manager.new_native_ptr(&mut native, 32, false);
        let _pinned = manager.new_native_ptr(&mut native, 16, false);
        let cursor = manager.native_heap_state().unwrap().heap_cursor;
        assert_eq!(neighbour, data + 64);

        assert!(manager.dispose_native_handle(&mut native, handle).is_some());
        manager.dispose_native_ptr(neighbour);
        let allocator = manager.native_allocator().unwrap();
        assert_eq!(
            allocator.free_ptr_blocks,
            vec![ProcessPtrRecord {
                ptr: data,
                size: 96,
            }]
        );
        assert_eq!(
            allocator.free_handle_blocks,
            vec![ProcessHandleRecord {
                handle,
                ptr: 0,
                size: 0,
                capacity: 0,
            }]
        );

        // Larger than either freed block alone, so it needs the merge.
        assert_eq!(manager.new_native_ptr(&mut native, 90, false), data);
        assert_eq!(manager.native_heap_state().unwrap().heap_cursor, cursor);
        assert!(manager.native_allocator().unwrap().free_ptr_blocks.is_empty());

        // The master pointer is recycled by the next NewHandle.
        assert_eq!(manager.new_native_handle(&mut native, 8, false), handle);
    }

    #[test]
    fn native_handle_in_place_growth_preserves_locked_prefix_and_clears_shrunk_tail() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0xA5; 0x200]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x200,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let handle = manager.new_native_handle(&mut native, 16, false);
        let original = manager.native_allocation(handle).unwrap().ptr;
        native.write_bytes(original, b"keep me!obsolete").unwrap();
        manager.set_state_for_handle(handle, 0x80);
        assert_eq!(
            manager.set_native_handle_size(&mut native, handle, 8),
            ProcessMemoryManager::NO_ERR
        );
        for size in [20, 36, 52] {
            assert_eq!(
                manager.set_native_handle_size(&mut native, handle, size),
                ProcessMemoryManager::NO_ERR
            );
            let record = manager.native_allocation(handle).unwrap();
            assert_eq!((record.ptr, record.size), (original, size));
            assert_eq!(native.read_u32_be(handle), Some(original));
            let mut prefix = [0; 8];
            native.read_bytes_into(original, &mut prefix).unwrap();
            assert_eq!(&prefix, b"keep me!");
            for offset in 8..size {
                assert_eq!(native.read_u8(original + offset), Some(0));
            }
        }
    }

    #[test]
    fn locked_empty_native_handle_moves_to_grow_but_locked_data_stays() {
        // Quake's options dialog locks each empty NewHandle before sizing it.
        // An empty block has no bytes to keep in place, so it may move;
        // a locked block with data still cannot. Inside Macintosh: Memory
        // (1992), pp. 2-40--2-41.
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0xA5; 0x200]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x200,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let empty = manager.new_native_handle(&mut native, 0, false);
        let filled = manager.new_native_handle(&mut native, 8, false);
        let _pinned = manager.new_native_ptr(&mut native, 16, false);
        let empty_block = manager.native_allocation(empty).unwrap().ptr;
        let filled_block = manager.native_allocation(filled).unwrap().ptr;
        manager.set_state_for_handle(empty, 0x80);
        manager.set_state_for_handle(filled, 0x80);

        assert_eq!(
            manager.set_native_handle_size(&mut native, empty, 28),
            ProcessMemoryManager::NO_ERR
        );
        let grown = manager.native_allocation(empty).unwrap();
        assert_ne!(grown.ptr, empty_block);
        assert_eq!(grown.size, 28);
        assert_eq!(native.read_u32_be(empty), Some(grown.ptr));
        assert!((0..28).all(|offset| native.read_u8(grown.ptr + offset) == Some(0)));
        assert_eq!(manager.state_for_handle(empty), Some(0x80));

        assert_eq!(
            manager.set_native_handle_size(&mut native, filled, 28),
            ProcessMemoryManager::MEM_FULL_ERR
        );
        let kept = manager.native_allocation(filled).unwrap();
        assert_eq!((kept.ptr, kept.size), (filled_block, 8));
    }

    #[test]
    fn process_memory_manager_releases_relocated_native_handle_blocks() {
        // SetHandleSize moves a block that cannot grow in place; the old
        // block becomes free and a later relocation may use free space.
        // Inside Macintosh: Memory (1992), pp. 2-40--2-41.
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x200]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x200,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let handle = manager.new_native_handle(&mut native, 16, false);
        let original = manager.native_allocation(handle).unwrap().ptr;
        native.write_bytes(original, b"relocated bytes!").unwrap();
        let hole = manager.new_native_ptr(&mut native, 64, false);
        let _pinned = manager.new_native_ptr(&mut native, 16, false);
        manager.dispose_native_ptr(hole);
        let cursor = manager.native_heap_state().unwrap().heap_cursor;

        // The block cannot extend in place: it moves into the freed 64-byte
        // hole instead of growing the heap, and its old block is released.
        assert_eq!(
            manager.set_native_handle_size(&mut native, handle, 48),
            ProcessMemoryManager::NO_ERR
        );
        let grown = manager.native_allocation(handle).unwrap();
        assert_eq!(grown.ptr, hole);
        assert_eq!(native.read_u32_be(handle), Some(hole));
        assert_eq!(
            (0..16)
                .map(|offset| native.read_u8(hole + offset))
                .collect::<Option<Vec<_>>>(),
            Some(b"relocated bytes!".to_vec())
        );
        assert_eq!(manager.native_heap_state().unwrap().heap_cursor, cursor);
        let mut free = manager.native_allocator().unwrap().free_ptr_blocks.clone();
        free.sort_by_key(|record| record.ptr);
        assert_eq!(
            free,
            vec![
                ProcessPtrRecord {
                    ptr: original,
                    size: 16,
                },
                ProcessPtrRecord {
                    ptr: hole + 48,
                    size: 16,
                },
            ]
        );
    }

    #[test]
    fn process_memory_manager_reallocates_native_ptrs_atomically() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x100]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x100,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let original = manager.new_native_ptr(&mut native, 8, false);
        native.write_bytes(original, b"payload!").unwrap();
        let detached = manager.detached_clone();

        assert_eq!(
            manager.reallocate_native_ptr(&mut native, original, u32::MAX),
            0
        );
        assert_eq!(
            (0..8)
                .map(|offset| native.read_u8(original + offset))
                .collect::<Option<Vec<_>>>(),
            Some(b"payload!".to_vec())
        );
        assert!(manager
            .native_allocator()
            .unwrap()
            .ptrs
            .iter()
            .any(|record| record.ptr == original));

        let replacement = manager.reallocate_native_ptr(&mut native, original, 24);

        assert_ne!(replacement, 0);
        assert_ne!(replacement, original);
        assert_eq!(
            (0..8)
                .map(|offset| native.read_u8(replacement + offset))
                .collect::<Option<Vec<_>>>(),
            Some(b"payload!".to_vec())
        );
        let allocator = manager.native_allocator().unwrap();
        assert_eq!(
            allocator.ptrs,
            vec![ProcessPtrRecord {
                ptr: replacement,
                size: 24,
            }]
        );
        assert_eq!(
            allocator.free_ptr_blocks,
            vec![ProcessPtrRecord {
                ptr: original,
                size: 8,
            }]
        );
        assert_eq!(
            detached.native_allocator().unwrap().ptrs,
            vec![ProcessPtrRecord {
                ptr: original,
                size: 8,
            }]
        );
    }

    #[test]
    fn process_ptr_disposal_leaves_detached_allocator_independent() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let ptr = HEAP_BASE + 0x20;
        let record = ProcessPtrRecord { ptr, size: 24 };
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE + 0x100,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[record],
            &[],
            &[],
        );
        let detached = manager.detached_clone();
        let mut bus = MacMemoryBus::new(0x20_0000);
        manager.attach_classic_memory_bus(&mut bus);

        assert_eq!(manager.dispose_process_ptr(&mut bus, ptr), Some(record));
        assert_eq!(manager.process_ptr_size(&bus, ptr), None);
        assert_eq!(detached.native_allocator().unwrap().ptrs, vec![record]);
        assert!(detached
            .native_allocator()
            .unwrap()
            .free_ptr_blocks
            .is_empty());
    }

    #[test]
    fn process_heap_tail_reclamation_preserves_unrelated_and_detached_allocations() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let retained_ptr = ProcessPtrRecord {
            ptr: HEAP_BASE + 0x20,
            size: 16,
        };
        let reclaimed_handle = ProcessHandleRecord {
            handle: HEAP_BASE + 0x60,
            ptr: HEAP_BASE + 0x70,
            size: 8,
            capacity: 16,
        };
        let reclaimed_ptr = ProcessPtrRecord {
            ptr: HEAP_BASE + 0x80,
            size: 128,
        };
        let unrelated_free = ProcessPtrRecord {
            ptr: HEAP_BASE + 0x10,
            size: 8,
        };
        let reclaimed_free = ProcessPtrRecord {
            ptr: HEAP_BASE + 0xf0,
            size: 8,
        };
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE + 0x100,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: -108,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[retained_ptr, reclaimed_ptr],
            &[unrelated_free, reclaimed_free],
            &[reclaimed_handle],
        );
        let detached = manager.detached_clone();

        assert!(manager.reclaim_native_heap_tail(
            reclaimed_handle.handle,
            &[reclaimed_ptr.ptr],
            Some(reclaimed_handle.handle),
        ));

        let allocator = manager.native_allocator().unwrap();
        assert_eq!(allocator.heap.heap_cursor, reclaimed_handle.handle);
        assert_eq!(allocator.heap.last_mem_error, ProcessMemoryManager::NO_ERR);
        assert_eq!(allocator.ptrs, vec![retained_ptr]);
        assert_eq!(allocator.free_ptr_blocks, vec![unrelated_free]);
        assert!(allocator.free_handle_blocks.is_empty());

        let detached_allocator = detached.native_allocator().unwrap();
        assert_eq!(detached_allocator.heap.heap_cursor, HEAP_BASE + 0x100);
        assert_eq!(detached_allocator.ptrs, vec![retained_ptr, reclaimed_ptr]);
        assert_eq!(
            detached_allocator.free_ptr_blocks,
            vec![unrelated_free, reclaimed_free]
        );
        assert_eq!(
            detached_allocator.free_handle_blocks,
            vec![reclaimed_handle]
        );
    }

    #[test]
    fn native_transaction_restore_preserves_shared_indexes() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let ptr = ProcessPtrRecord {
            ptr: HEAP_BASE + 0x20,
            size: 24,
        };
        let handle = ProcessHandleRecord {
            handle: HEAP_BASE + 0x40,
            ptr: HEAP_BASE + 0x50,
            size: 16,
            capacity: 16,
        };
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE + 0x80,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[ptr],
            &[],
            &[],
        );
        manager.register_native_handle_records([(handle, 0x40)]);
        let shared_reverse_index = manager.ptr_to_handle.clone();
        let shared_state_index = manager.handle_state_bits.clone();
        let snapshot = manager.detached_clone();

        manager.dispose_native_ptr(ptr.ptr);
        manager.set_state_for_handle(handle.handle, 0x80);
        manager.restore_native_snapshot(snapshot);

        assert_eq!(shared_reverse_index.get(&handle.ptr), Some(handle.handle));
        assert_eq!(shared_state_index.get(&handle.handle), Some(0x40));
        assert_eq!(manager.native_allocator().unwrap().ptrs, vec![ptr]);
        assert!(manager
            .native_allocator()
            .unwrap()
            .free_ptr_blocks
            .is_empty());
    }

    #[test]
    fn transaction_restore_preserves_attached_classic_allocator_state() {
        let mut manager = ProcessMemoryManager::default();
        let mut bus = MacMemoryBus::new(8 * 1024 * 1024);
        manager.attach_classic_memory_bus(&mut bus);
        let original = manager.new_classic_ptr(&mut bus, 24);
        let snapshot = manager.detached_clone();

        manager.dispose_process_ptr(&mut bus, original);
        let replacement = manager.new_classic_ptr(&mut bus, 16);
        assert_eq!(replacement, original);
        manager.restore_native_snapshot(snapshot);

        assert_eq!(manager.classic_allocation_size(original), Some(24));
        assert_eq!(bus.get_alloc_size(original), Some(24));
        let next = manager.new_classic_ptr(&mut bus, 16);
        assert_eq!(next, original + 24);
    }

    #[test]
    fn process_memory_manager_native_allocations_are_immediately_cross_isa_visible() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);

        let handle = manager.new_native_handle(&mut native, 24, true);
        let record = manager.native_allocation(handle).unwrap();
        native.write_bytes(record.ptr, b"native").unwrap();

        assert_eq!(bus.read_long(handle), record.ptr);
        assert_eq!(bus.read_bytes(record.ptr, 6), b"native");
        bus.write_byte(record.ptr + 6, b'!');
        assert_eq!(native.read_u8(record.ptr + 6), Some(b'!'));
    }

    #[test]
    fn process_memory_manager_copies_and_appends_native_handle_bytes_cross_isa() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);

        let handle = manager.copy_bytes_to_new_native_handle(&mut native, b"native");
        let original = manager.native_allocation(handle).unwrap();
        assert_eq!(bus.read_bytes(original.ptr, 6), b"native");

        let blocking_ptr = manager.new_native_ptr(&mut native, 16, false);
        assert_ne!(blocking_ptr, 0);
        assert_eq!(
            manager.append_bytes_to_native_handle(&mut native, handle, b" process memory manager",),
            ProcessMemoryManager::NO_ERR
        );

        let appended = manager.native_allocation(handle).unwrap();
        assert_ne!(appended.ptr, original.ptr);
        assert_eq!(bus.read_long(handle), appended.ptr);
        assert_eq!(
            bus.read_bytes(appended.ptr, appended.size as usize),
            b"native process memory manager"
        );
        bus.write_byte(appended.ptr + appended.size - 1, b'!');
        assert_eq!(native.read_u8(appended.ptr + appended.size - 1), Some(b'!'));
    }

    #[test]
    fn process_memory_manager_materializes_native_resources_immediately() {
        const HEAP_BASE: u32 = 0x0300_0000;
        let mut native = GuestAddressSpace::new();
        native.add_region(HEAP_BASE, vec![0; 0x1000]);
        let mut manager = ProcessMemoryManager::default();
        manager.publish_native_allocator(
            ProcessNativeHeapState {
                heap_base: HEAP_BASE,
                heap_cursor: HEAP_BASE,
                heap_limit: HEAP_BASE + 0x1000,
                last_mem_error: 0,
                heap_maximized: false,
                master_pointer_blocks_requested: 0,
            },
            &[],
            &[],
            &[],
        );
        let mut bus = MacMemoryBus::new(0x2000);
        let shared = native.shared_view();
        bus.attach_guest_address_space(shared);

        let unloaded = manager.new_native_resource_handle(&mut native, None);
        assert_ne!(unloaded, 0);
        assert_eq!(bus.read_long(unloaded), 0);
        assert_eq!(manager.state_for_handle(unloaded), Some(0x60));
        // The emptied placeholder block returned to the heap tail.
        assert!(manager.native_allocator().unwrap().free_ptr_blocks.is_empty());
        let cursor_before_load = manager.native_heap_state().unwrap().heap_cursor;
        let detached = manager.detached_clone();

        assert_eq!(
            manager.load_native_resource_handle(&mut native, unloaded, b"resource"),
            ProcessMemoryManager::NO_ERR
        );
        let loaded = manager.native_allocation(unloaded).unwrap();
        assert_eq!(loaded.ptr, cursor_before_load);
        assert_eq!(
            manager.native_heap_state().unwrap().heap_cursor,
            cursor_before_load + ProcessNativeMemoryManager::native_allocation_size(8).unwrap()
        );
        assert_eq!(manager.recover_handle(loaded.ptr), Some(unloaded));
        assert_eq!(
            bus.read_bytes(loaded.ptr, loaded.size as usize),
            b"resource"
        );
        assert_eq!(manager.state_for_handle(unloaded), Some(0x60));

        let second = manager.new_native_resource_handle(&mut native, Some(b"second"));
        assert_ne!(second, 0);
        assert_ne!(second, unloaded);
        assert_eq!(manager.state_for_handle(second), Some(0x60));
        assert_eq!(manager.native_handle_records().len(), 2);

        assert_eq!(
            detached.native_allocation(unloaded),
            Some(ProcessHandleRecord {
                handle: unloaded,
                ptr: 0,
                size: 0,
                capacity: 0,
            })
        );
        assert_eq!(detached.native_allocation(second), None);
        assert_eq!(detached.state_for_handle(unloaded), Some(0x60));
    }

    #[test]
    fn native_handle_registration_tracks_relocation_without_discarding_classic_handles() {
        let mut manager = ProcessMemoryManager::default();
        manager.track_handle_ptr(0x2200, 0x1100);

        manager.register_native_handle_records([
            (
                ProcessHandleRecord {
                    handle: 0x3300,
                    ptr: 0x4400,
                    size: 16,
                    capacity: 32,
                },
                0x80,
            ),
            (
                ProcessHandleRecord {
                    handle: 0x5500,
                    ptr: 0x6600,
                    size: 48,
                    capacity: 64,
                },
                0x40,
            ),
            (
                ProcessHandleRecord {
                    handle: 0x8800,
                    ptr: 0,
                    size: 0,
                    capacity: 0,
                },
                0x40,
            ),
        ]);
        assert_eq!(manager.handle_for_ptr(0x2200), Some(0x1100));
        assert_eq!(manager.handle_for_ptr(0x4400), Some(0x3300));
        assert_eq!(manager.handle_for_ptr(0x6600), Some(0x5500));
        assert_eq!(manager.handle_state(0x3300), 0x80);
        assert_eq!(manager.handle_state(0x5500), 0x40);
        assert_eq!(manager.native_allocation(0x3300).unwrap().size, 16);
        assert_eq!(manager.native_allocation(0x8800).unwrap().ptr, 0);
        assert_eq!(manager.handle_state(0x8800), 0x40);

        manager.register_native_handle_records([(
            ProcessHandleRecord {
                handle: 0x3300,
                ptr: 0x7700,
                size: 80,
                capacity: 96,
            },
            0xc0,
        )]);
        assert_eq!(manager.handle_for_ptr(0x2200), Some(0x1100));
        assert_eq!(manager.handle_for_ptr(0x4400), None);
        assert_eq!(manager.handle_for_ptr(0x6600), None);
        assert_eq!(manager.handle_for_ptr(0x7700), Some(0x3300));
        assert_eq!(manager.handle_state(0x3300), 0xc0);
        assert_eq!(manager.handle_state(0x5500), 0);
        assert_eq!(manager.native_allocation(0x3300).unwrap().size, 80);
        assert_eq!(manager.native_allocation(0x5500), None);
    }

    #[test]
    fn apple_event_dispatch_prefers_application_exact_and_wildcard_entries() {
        let handlers = SharedProcessAppleEventHandlers::default();
        let wildcard = u32::from_be_bytes(*b"****");
        let event_class = u32::from_be_bytes(*b"aevt");
        let event_id = u32::from_be_bytes(*b"oapp");
        for (is_system, class, id, pointer, refcon) in [
            (true, event_class, event_id, 0x1000, 1),
            (false, wildcard, wildcard, 0x2000, 2),
            (false, event_class, wildcard, 0x3000, 3),
            (false, event_class, event_id, 0x4000, 4),
        ] {
            handlers.install(
                is_system,
                class,
                id,
                ProcessAppleEventHandler {
                    procedure: GuestProcedure::raw_m68k(pointer),
                    refcon,
                },
            );
        }

        assert_eq!(
            handlers
                .handler_for(event_class, event_id, wildcard)
                .map(|handler| (handler.procedure.original_pointer, handler.refcon)),
            Some((0x4000, 4))
        );
        assert!(handlers.remove(false, event_class, event_id, 0));
        assert_eq!(
            handlers
                .handler_for(event_class, event_id, wildcard)
                .map(|handler| (handler.procedure.original_pointer, handler.refcon)),
            Some((0x3000, 3))
        );
        assert!(handlers.remove(false, event_class, wildcard, 0x3000));
        assert!(!handlers.remove(false, wildcard, wildcard, 0x9998));
        assert_eq!(
            handlers
                .handler_for(event_class, event_id, wildcard)
                .map(|handler| (handler.procedure.original_pointer, handler.refcon)),
            Some((0x2000, 2))
        );
    }

    #[test]
    fn attached_apple_event_tables_share_mutations_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessAppleEventHandlers::default();
        let mut native = SharedProcessAppleEventHandlers::default();
        context.attach_apple_event_handlers(&mut classic);
        context.attach_apple_event_handlers(&mut native);
        let detached = native.clone();
        let event_class = u32::from_be_bytes(*b"misc");
        let event_id = u32::from_be_bytes(*b"slct");

        classic.install(
            false,
            event_class,
            event_id,
            ProcessAppleEventHandler {
                procedure: GuestProcedure::raw_m68k(0x4000),
                refcon: 0x1234_5678,
            },
        );

        assert_eq!(
            native.get(false, event_class, event_id),
            classic.get(false, event_class, event_id)
        );
        assert_eq!(detached.get(false, event_class, event_id), None);
        assert_eq!(classic.len(), 1);
        assert_eq!(native.len(), 1);
        assert_eq!(detached.len(), 0);
    }

    #[test]
    fn attached_apple_event_descriptors_share_backing_and_detach_clones() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessAppleEventDescriptors::default();
        let mut native = SharedProcessAppleEventDescriptors::default();
        context.attach_apple_event_descriptors(&mut classic);
        context.attach_apple_event_descriptors(&mut native);
        let detached = native.clone();
        let record = 0x1000;
        let copied_record = 0x1010;
        let handle = 0x2000;
        let keyword = u32::from_be_bytes(*b"----");
        let value = ProcessAeDescriptor {
            attributes: Default::default(),
            desc_type: u32::from_be_bytes(*b"TEXT"),
            data: b"shared".to_vec(),
            fields: HashMap::new(),
            items: Vec::new(),
        };
        let mut list = ProcessAeDescriptor {
            attributes: Default::default(),
            desc_type: u32::from_be_bytes(*b"list"),
            data: Vec::new(),
            fields: HashMap::new(),
            items: vec![(keyword, value.clone())],
        };
        classic.with_mut(|state| {
            state.descriptors.insert(record, list.clone());
            state.descriptors.insert(copied_record, list.clone());
            state.backing.insert(handle, list.clone());
        });

        assert_eq!(native.backing.get(&handle).unwrap().items[0].1, value);
        list.items.push((
            u32::from_be_bytes(*b"pnam"),
            ProcessAeDescriptor {
                attributes: Default::default(),
                desc_type: u32::from_be_bytes(*b"long"),
                data: 42u32.to_be_bytes().to_vec(),
                fields: HashMap::new(),
                items: Vec::new(),
            },
        ));
        native.with_mut(|state| {
            state.backing.insert(handle, list.clone());
            state.descriptors.remove(&record);
        });

        assert_eq!(classic.backing.get(&handle).unwrap().items.len(), 2);
        assert!(classic.descriptors.contains_key(&copied_record));
        assert!(!classic.descriptors.contains_key(&record));
        assert!(detached.backing.is_empty());
        assert!(detached.descriptors.is_empty());
    }

    #[test]
    fn attached_apple_event_launch_state_shares_one_shot_claim_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessAppleEventLaunchState::default();
        let mut native = SharedProcessAppleEventLaunchState::default();
        context.attach_apple_event_launch_state(&mut classic);
        context.attach_apple_event_launch_state(&mut native);
        let detached = native.clone();

        classic.reset_for_launch(true);
        assert!(native.is_high_level_event_aware());
        assert!(classic.claim_open_application_event());
        assert!(native.is_open_application_event_sent());
        assert!(!native.claim_open_application_event());
        assert!(!detached.is_high_level_event_aware());
        assert!(!detached.is_open_application_event_sent());

        native.reset_for_launch(false);
        assert!(!classic.is_high_level_event_aware());
        assert!(!classic.claim_open_application_event());
    }

    #[test]
    fn attached_classic_file_maps_share_mutations_while_clones_detach() {
        let context = ProcessContext::default();
        let mut native = SharedProcessFileSystem::default();
        let mut first_data = SharedProcessValue::<ProcessForkMap>::default();
        let mut first_resources = SharedProcessValue::<ProcessForkMap>::default();
        first_data.insert("Existing".to_string(), b"before".to_vec());
        let mut second_data = SharedProcessValue::<ProcessForkMap>::default();
        let mut second_resources = SharedProcessValue::<ProcessForkMap>::default();

        context.attach_classic_file_system(&mut first_data, &mut first_resources);
        context.attach_classic_file_system(&mut second_data, &mut second_resources);
        context.attach_file_system(&mut native);
        let detached_data = second_data.clone();
        let detached_resources = second_resources.clone();

        native.with_mut(|file_system| {
            file_system.vfs_files.push(ProcessVfsFileRecord {
                path: "Created".to_string(),
                data: b"native".to_vec().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: true,
            });
        });
        native.push_vfs_resource_file(ProcessVfsResourceFileRecord {
            path: "Created".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 8,
            raw_data: Some(b"resource".to_vec().into()),
            map_attrs: 0,
            dirty: true,
        });

        second_data
            .with_entry_mut("Existing", |bytes| bytes.extend_from_slice(b"-after"))
            .unwrap();
        first_resources.insert("Existing".to_string(), b"resource".to_vec());
        second_resources
            .with_entry_mut("Created", |bytes| bytes.extend_from_slice(b"-classic"))
            .unwrap();

        assert!(first_data.ptr_eq(&second_data));
        assert!(first_resources.ptr_eq(&second_resources));
        assert_eq!(first_data.get("Existing").unwrap(), b"before-after");
        assert_eq!(second_data.get("Created").unwrap(), b"native");
        assert_eq!(second_resources.get("Existing").unwrap(), b"resource");
        assert_eq!(
            native.vfs_resource_files[0]
                .raw_data
                .as_ref()
                .unwrap()
                .as_slice(),
            b"resource-classic"
        );
        assert_eq!(detached_data.get("Existing").unwrap(), b"before");
        assert!(!detached_data.contains_key("Created"));
        assert!(detached_resources.is_empty());
    }

    #[test]
    fn attached_classic_catalogues_share_mutations_while_clones_detach() {
        let context = ProcessContext::default();
        let mut first_directories = SharedProcessValue::from_value(
            vec![ProcessVfsDirectory {
                dir_id: 2,
                parent_dir_id: 1,
                path: String::new(),
                creator: u32::from_be_bytes(*b"MACS"),
                file_type: u32::from_be_bytes(*b"fold"),
                finder_flags: 0,
                dirty: false,
            }]
            .into(),
        );
        let mut first_metadata =
            SharedProcessValue::<ProcessVfsMetadataMap>::default();
        let mut first_locked_files = SharedProcessValue::<HashSet<String>>::default();
        let mut first_next_dir_id = SharedProcessValue::from_value(16);
        let mut first_next_file_id = SharedProcessValue::from_value(32);
        let mut first_next_timestamp = SharedProcessValue::from_value(1);
        let mut first_default_dir_id = SharedProcessValue::from_value(2);

        context.attach_classic_vfs_catalogue(
            &mut first_directories,
            &mut first_metadata,
            &mut first_locked_files,
            &mut first_next_dir_id,
            &mut first_next_file_id,
            &mut first_next_timestamp,
            &mut first_default_dir_id,
        );

        let mut second_metadata =
            SharedProcessValue::<ProcessVfsMetadataMap>::default();
        let mut second_directories = SharedProcessValue::<ProcessVfsDirectoryRecords>::default();
        let mut second_locked_files = SharedProcessValue::<HashSet<String>>::default();
        let mut second_next_dir_id = SharedProcessValue::from_value(16);
        let mut second_next_file_id = SharedProcessValue::from_value(32);
        let mut second_next_timestamp = SharedProcessValue::from_value(1);
        let mut second_default_dir_id = SharedProcessValue::from_value(2);
        context.attach_classic_vfs_catalogue(
            &mut second_directories,
            &mut second_metadata,
            &mut second_locked_files,
            &mut second_next_dir_id,
            &mut second_next_file_id,
            &mut second_next_timestamp,
            &mut second_default_dir_id,
        );
        assert!(first_directories.ptr_eq(&second_directories));
        let detached_directories = second_directories.clone();
        let detached_default_dir_id = second_default_dir_id.clone();

        first_directories.push(ProcessVfsDirectory {
            dir_id: 16,
            parent_dir_id: 2,
            path: "Games".to_string(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"fold"),
            finder_flags: 0x0400,
            dirty: true,
        });
        first_next_dir_id.with_mut(|next_dir_id| *next_dir_id = 17);
        first_default_dir_id.with_mut(|default_dir_id| *default_dir_id = 16);

        assert!(second_directories
            .iter()
            .any(|directory| directory.path == "Games"));
        assert_eq!(
            second_directories
                .iter()
                .find(|directory| directory.dir_id == 16)
                .map(|directory| directory.path.as_str()),
            Some("Games")
        );
        assert_eq!(*second_next_dir_id, 17);
        assert_eq!(*second_default_dir_id, 16);
        assert!(!detached_directories
            .iter()
            .any(|directory| directory.path == "Games"));
        assert_eq!(*detached_default_dir_id, 2);
    }

    #[test]
    fn attached_file_systems_share_catalogue_state_while_clones_detach() {
        let context = ProcessContext::default();
        let mut files = SharedProcessFileSystem::default();
        files.with_mut(|file_system| {
            file_system.vfs_files.push(ProcessVfsFileRecord {
                path: "Existing".to_string(),
                data: b"data".to_vec().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
        });
        let mut first = SharedProcessFileSystem::from_state(ProcessFileSystemState {
            vfs_volumes: SharedProcessValue::from_value(vec![ProcessVfsVolumeRecord {
                ref_num: -1,
                name: "Macintosh HD".to_string(),
                root_dir_id: 2,
                attributes: 0,
                file_count: 1,
                allocation_block_count: 100,
                allocation_block_size: 4096,
                clump_size: 4096,
                free_blocks: 50,
                bitmap_start: 3,
                allocation_pointer: 4,
                allocation_start: 5,
                next_catalog_id: 17,
                created_date: 1,
                modified_date: 2,
            }]),
            vfs_directories: SharedProcessValue::from_value(
                vec![ProcessVfsDirectory {
                    dir_id: 2,
                    parent_dir_id: 1,
                    path: String::new(),
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    dirty: false,
                }]
                .into(),
            ),
            next_vfs_dir_id: SharedProcessValue::from_value(16),
            default_dir_id: SharedProcessValue::from_value(2),
            ..ProcessFileSystemState::default()
        });
        let mut second = SharedProcessFileSystem::default();

        context.attach_file_system(&mut files);
        context.attach_file_system(&mut first);
        context.attach_file_system(&mut second);
        let detached = second.clone();

        first.vfs_directories.push(ProcessVfsDirectory {
            dir_id: 16,
            parent_dir_id: 2,
            path: "Games".to_string(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"fold"),
            finder_flags: 0x0400,
            dirty: true,
        });
        first
            .vfs_volumes
            .with_mut(|volumes| volumes[0].file_count = 2);
        first
            .next_vfs_dir_id
            .with_mut(|next_dir_id| *next_dir_id = 17);
        first
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = 16);

        assert!(files.ptr_eq(&first));
        assert!(first.ptr_eq(&second));
        assert_eq!(second.vfs_files[0].data, b"data");
        assert_eq!(second.vfs_directories[1].path, "Games");
        assert_eq!(second.vfs_volumes[0].file_count, 2);
        assert_eq!(second.next_vfs_dir_id, 17);
        assert_eq!(second.default_dir_id, 16);
        assert_eq!(detached.vfs_directories.len(), 1);
        assert_eq!(detached.vfs_volumes[0].file_count, 1);
        assert_eq!(detached.next_vfs_dir_id, 16);
        assert_eq!(detached.default_dir_id, 2);
    }

    #[test]
    fn attached_file_systems_share_launched_application_path_while_detaching_clones() {
        let context = ProcessContext::default();
        let mut source = SharedProcessFileSystem::from_state(ProcessFileSystemState {
            launched_app_path: Some("Apps/Main App".to_string()),
            ..ProcessFileSystemState::default()
        });
        let mut native = SharedProcessFileSystem::default();

        context.attach_file_system(&mut source);
        context.attach_file_system(&mut native);
        assert!(source.ptr_eq(&native));
        assert_eq!(native.launched_app_path.as_deref(), Some("Apps/Main App"));

        let detached_clone = native.clone();
        let detached_snapshot = native.detached_vfs_snapshot();
        native.with_mut(|file_system| {
            file_system.launched_app_path = Some("Apps/Other App".to_string());
        });

        assert_eq!(source.launched_app_path.as_deref(), Some("Apps/Other App"));
        assert_eq!(
            detached_clone.launched_app_path.as_deref(),
            Some("Apps/Main App")
        );
        assert_eq!(
            detached_snapshot.launched_app_path.as_deref(),
            Some("Apps/Main App")
        );
    }

    #[test]
    #[should_panic(expected = "cannot attach two different launched application paths")]
    fn attaching_file_systems_rejects_conflicting_launched_application_paths() {
        let context = ProcessContext::default();
        let mut first = SharedProcessFileSystem::from_state(ProcessFileSystemState {
            launched_app_path: Some("Apps/Main App".to_string()),
            ..ProcessFileSystemState::default()
        });
        let mut second = SharedProcessFileSystem::from_state(ProcessFileSystemState {
            launched_app_path: Some("Apps/Other App".to_string()),
            ..ProcessFileSystemState::default()
        });

        context.attach_file_system(&mut first);
        context.attach_file_system(&mut second);
    }

    #[test]
    fn attached_file_systems_share_open_stdio_vfs_and_deletion_records_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessFileSystem::default();
        classic.with_mut(|file_system| {
            file_system.files.push(ProcessOpenFileRecord {
                ref_num: 7,
                path: "Classic/first.bin".to_string(),
                position: 3,
            });
            file_system.stdio_streams.insert(
                0x1000,
                ProcessStdioStreamRecord {
                    pushback: None,
                    ref_num: Some(7),
                    path: Some("Classic/first.bin".to_string()),
                    position: 3,
                    standard: false,
                    readable: true,
                    writable: false,
                    append: false,
                    closed: false,
                    eof: false,
                    error: false,
                },
            );
            file_system.vfs_files.push(ProcessVfsFileRecord {
                path: "Classic/first.bin".to_string(),
                data: b"classic".to_vec().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
            file_system
                .deleted_vfs_file_paths
                .push("Classic/removed.bin".to_string());
        });

        let mut native = SharedProcessFileSystem::default();
        context.attach_file_system(&mut classic);
        context.attach_file_system(&mut native);
        assert!(classic.ptr_eq(&native));
        let detached = native.clone();

        native.with_mut(|file_system| {
            file_system.files.push(ProcessOpenFileRecord {
                ref_num: 8,
                path: "Native/second.bin".to_string(),
                position: 11,
            });
            file_system.stdio_streams.insert(
                0x2000,
                ProcessStdioStreamRecord {
                    pushback: None,
                    ref_num: Some(8),
                    path: Some("Native/second.bin".to_string()),
                    position: 11,
                    standard: false,
                    readable: true,
                    writable: true,
                    append: true,
                    closed: false,
                    eof: false,
                    error: false,
                },
            );
            file_system.vfs_files.push(ProcessVfsFileRecord {
                path: "Native/second.bin".to_string(),
                data: b"native".to_vec().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: true,
            });
            file_system
                .deleted_vfs_file_paths
                .push("Native/removed.bin".to_string());
        });

        assert_eq!(classic.files[1].path, "Native/second.bin");
        assert_eq!(classic.stdio_streams[&0x2000].position, 11);
        assert_eq!(classic.vfs_files[1].data, b"native");
        assert_eq!(
            classic.deleted_vfs_file_paths,
            ["Classic/removed.bin", "Native/removed.bin"]
        );

        assert_eq!(detached.files.len(), 1);
        assert_eq!(detached.stdio_streams.len(), 1);
        assert_eq!(detached.vfs_files.len(), 1);
        assert_eq!(detached.deleted_vfs_file_paths, ["Classic/removed.bin"]);
    }

    #[test]
    fn attached_file_systems_share_completion_fifo_while_clones_detach() {
        let first_completion = PendingFileCompletion {
            parameter_block: 0x1000,
            completion_addr: 0x2000,
            result: 0,
        };
        let second_completion = PendingFileCompletion {
            parameter_block: 0x3000,
            completion_addr: 0x4000,
            result: -39,
        };
        let third_completion = PendingFileCompletion {
            parameter_block: 0x5000,
            completion_addr: 0x6000,
            result: -51,
        };

        let process_state = ProcessFileSystemState::default();
        process_state.pending_completions.push_back(first_completion);
        let context = ProcessContext::with_file_system(
            SharedProcessFileSystem::from_state(process_state),
        );

        let adapter_state = ProcessFileSystemState::default();
        adapter_state
            .pending_completions
            .push_back(second_completion);
        let mut first = SharedProcessFileSystem::from_state(adapter_state);
        let mut second = SharedProcessFileSystem::default();
        context.attach_file_system(&mut first);
        context.attach_file_system(&mut second);

        assert!(first
            .pending_completions
            .ptr_eq(&second.pending_completions));
        second.pending_completions.push_back(third_completion);
        let detached = second.clone();

        assert_eq!(first.pending_completions.pop_front(), Some(first_completion));
        assert_eq!(first.pending_completions.pop_front(), Some(second_completion));
        assert_eq!(first.pending_completions.pop_front(), Some(third_completion));
        assert!(second.pending_completions.is_empty());
        assert_eq!(
            detached.pending_completions.pop_front(),
            Some(first_completion)
        );
        assert_eq!(detached.pending_completions.len(), 2);
    }

    #[test]
    fn attaching_populated_file_systems_merges_persistent_catalogues() {
        let mut target_state = ProcessFileSystemState::default();
        target_state.vfs_files.push(ProcessVfsFileRecord {
            path: "Shared".to_string(),
            data: b"classic".to_vec().into(),
            creator: u32::from_be_bytes(*b"CLSC"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        target_state.push_vfs_resource_file(ProcessVfsResourceFileRecord {
            path: "Shared".to_string(),
            creator: u32::from_be_bytes(*b"CLSC"),
            file_type: u32::from_be_bytes(*b"APPL"),
            finder_flags: 0,
            resource_len: 16,
            raw_data: Some(b"classic-resource".to_vec().into()),
            map_attrs: 0,
            dirty: false,
        });
        target_state.push_vfs_resource(ProcessVfsResourceRecord {
            ref_num: 2,
            path: "Shared".to_string(),
            res_type: u32::from_be_bytes(*b"TEST"),
            res_id: 128,
            name: b"Target".to_vec(),
            data: b"target".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        let context =
            ProcessContext::with_file_system(SharedProcessFileSystem::from_state(target_state));

        let mut source_state = ProcessFileSystemState::default();
        for (path, data) in [
            ("Shared", b"native".as_slice()),
            ("Native", b"new".as_slice()),
        ] {
            source_state.vfs_files.push(ProcessVfsFileRecord {
                path: path.to_string(),
                data: data.to_vec().into(),
                creator: u32::from_be_bytes(*b"NATV"),
                file_type: u32::from_be_bytes(*b"TEXT"),
                finder_flags: 0,
                dirty: false,
            });
        }
        for (res_id, data) in [(128, b"source".as_slice()), (129, b"new".as_slice())] {
            source_state.push_vfs_resource(ProcessVfsResourceRecord {
                ref_num: 2,
                path: "Shared".to_string(),
                res_type: u32::from_be_bytes(*b"TEST"),
                res_id,
                name: Vec::new(),
                data: data.to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
        }
        let mut native = SharedProcessFileSystem::from_state(source_state);
        context.attach_file_system(&mut native);

        assert_eq!(native.vfs_files.len(), 2);
        assert_eq!(native.vfs_files[0].data, b"classic");
        assert_eq!(native.vfs_files[1].path, "Native");
        assert_eq!(native.vfs_files[1].data, b"new");
        assert_eq!(native.vfs_resources.len(), 2);
        assert_eq!(native.vfs_resources[0].data, b"target");
        assert_eq!(native.vfs_resources[1].res_id, 129);
        assert_eq!(native.vfs_resources[1].data, b"new");
        assert_eq!(
            native.vfs_resource_files.fork("Shared").unwrap(),
            b"classic-resource"
        );
    }

    #[test]
    fn native_catalogue_finds_parents_case_insensitively_with_the_first_match() {
        let directory = |dir_id, path: &str| ProcessVfsDirectory {
            dir_id,
            parent_dir_id: 2,
            path: path.into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        };
        let file = |path: &str, dirty| ProcessVfsFileRecord {
            path: path.into(),
            data: Vec::new().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty,
        };
        let mut state = ProcessFileSystemState::default();
        state.vfs_directories.with_mut(|directories| {
            directories.extend([
                directory(20, "Disc/Data"),
                // A second directory equal to the first ignoring case loses.
                directory(21, "DISC/DATA"),
                directory(22, "Disc/Data/Movies"),
            ]);
        });
        for path in [
            "disc/data/Clip",
            "disc/data/Notes",
            "DISC/DATA/Credits",
            "Disc/Data/MOVIES/Intro",
            "Disc/Data/MOVIES/Outro",
            "Loose",
            "Missing/File",
        ] {
            state.vfs_files.push(file(path, false));
        }
        state.vfs_files.push(file("Disc/Data/Saved", true));
        state.publish_native_vfs_catalogue();

        let parent = |state: &ProcessFileSystemState, path: &str| {
            state.classic_vfs_metadata[path].parent_dir_id
        };
        assert_eq!(parent(&state, "disc/data/Clip"), 20);
        assert_eq!(parent(&state, "disc/data/Notes"), 20);
        assert_eq!(parent(&state, "Disc/Data/MOVIES/Intro"), 22);
        assert_eq!(parent(&state, "Disc/Data/MOVIES/Outro"), 22);
        assert_eq!(parent(&state, "DISC/DATA/Credits"), 20);
        assert_eq!(parent(&state, "Loose"), 2);
        assert_eq!(parent(&state, "Missing/File"), 2);
        assert_eq!(parent(&state, "Disc/Data/Saved"), 20);
        // A file first published while dirty was modified after it was created.
        let saved = state.classic_vfs_metadata["Disc/Data/Saved"];
        assert!(saved.modified_date > saved.created_date);
        let clip = state.classic_vfs_metadata["disc/data/Clip"];
        assert_eq!(clip.modified_date, clip.created_date);

        // Republishing keeps file IDs and creation dates, and touches only
        // dirty files.
        let before = (*state.classic_vfs_metadata).clone();
        state.publish_native_vfs_catalogue();
        for (path, metadata) in state.classic_vfs_metadata.iter() {
            let previous = &before[path];
            assert_eq!(metadata.file_id, previous.file_id, "{path}");
            assert_eq!(metadata.created_date, previous.created_date, "{path}");
            if path == "Disc/Data/Saved" {
                assert!(metadata.modified_date > previous.modified_date);
            } else {
                assert_eq!(metadata.modified_date, previous.modified_date, "{path}");
            }
        }
    }

    #[test]
    fn publish_native_vfs_catalogue_cache_invalidates_on_file_and_directory_changes() {
        let mut state = ProcessFileSystemState::default();
        state.vfs_directories.with_mut(|dirs| {
            dirs.push(ProcessVfsDirectory {
                path: "Disc".to_string(),
                dir_id: 100,
                parent_dir_id: 2,
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
        });
        state.vfs_files.push(ProcessVfsFileRecord {
            path: "Disc/ReadOnly".to_string(),
            data: ProcessForkBytes::from(vec![1, 2, 3]),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        state.vfs_files.push(ProcessVfsFileRecord {
            path: "Disc/SaveFile".to_string(),
            data: ProcessForkBytes::from(vec![4, 5]),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"SAVE"),
            finder_flags: 0,
            dirty: true,
        });

        state.publish_native_vfs_catalogue();
        assert_eq!(
            state.classic_vfs_metadata["Disc/ReadOnly"].parent_dir_id,
            100
        );
        let save_mod_1 = state.classic_vfs_metadata["Disc/SaveFile"].modified_date;

        // Unchanged second publish hits the fast path while still advancing
        // the dirty file's modification timestamp.
        state.publish_native_vfs_catalogue();
        let save_mod_2 = state.classic_vfs_metadata["Disc/SaveFile"].modified_date;
        assert!(save_mod_2 > save_mod_1);

        let classic = state.classic_vfs_metadata.shared_handle();
        classic.with_mut(|map| {
            let replacement = map["Disc/SaveFile"];
            map.remove("Disc/ReadOnly");
            map.insert("Disc/Another".into(), replacement);
        });
        state.publish_native_vfs_catalogue();
        assert!(state.classic_vfs_metadata.contains_key("Disc/ReadOnly"));

        // Mutating an existing record through DerefMut invalidates the cache.
        state.vfs_files[0].file_type = u32::from_be_bytes(*b"DATA");
        state.publish_native_vfs_catalogue();
        assert_eq!(
            state.classic_vfs_metadata["Disc/ReadOnly"].file_type,
            u32::from_be_bytes(*b"DATA")
        );

        // Adding a new directory and file under it invalidates the cache.
        state.vfs_directories.with_mut(|dirs| {
            dirs.push(ProcessVfsDirectory {
                path: "Disc/Sub".to_string(),
                dir_id: 200,
                parent_dir_id: 100,
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
        });
        state.vfs_files.push(ProcessVfsFileRecord {
            path: "Disc/Sub/NewFile".to_string(),
            data: ProcessForkBytes::from(vec![9]),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        state.publish_native_vfs_catalogue();
        assert_eq!(
            state.classic_vfs_metadata["Disc/Sub/NewFile"].parent_dir_id,
            200
        );

        // Read-only access through with_mut(&mut ProcessVfsDirectoryRecords -> &[...])
        // keeps the revision intact, while mutating via a shared handle or replacing
        // the SharedProcessValue invalidates the cached catalogue.
        let cached_rev = state.vfs_directories.revision();
        state.vfs_directories.with_mut(|dirs| {
            assert_eq!(dirs.len(), 2);
        });
        assert_eq!(state.vfs_directories.revision(), cached_rev);

        let shared_dirs = state.vfs_directories.shared_handle();
        shared_dirs.with_mut(|dirs| dirs[1].dir_id = 250);
        state.publish_native_vfs_catalogue();
        assert_eq!(
            state.classic_vfs_metadata["Disc/Sub/NewFile"].parent_dir_id,
            250
        );

        state.vfs_directories = SharedProcessValue::from_value(
            vec![
                ProcessVfsDirectory {
                    path: "Disc".to_string(),
                    dir_id: 100,
                    parent_dir_id: 2,
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    dirty: false,
                },
                ProcessVfsDirectory {
                    path: "Disc/Sub".to_string(),
                    dir_id: 300,
                    parent_dir_id: 100,
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    dirty: false,
                },
            ]
            .into(),
        );
        state.publish_native_vfs_catalogue();
        assert_eq!(
            state.classic_vfs_metadata["Disc/Sub/NewFile"].parent_dir_id,
            300
        );
    }

    #[test]
    fn native_catalogue_parent_index_matches_the_linear_case_insensitive_search() {
        // The index must agree with the linear `eq_ignore_ascii_case` search it
        // replaced, including non-ASCII names, which neither folds, and paths
        // that repeat across mounted volumes or differ only by case.
        fn linear_parent_dir_id(directories: &[ProcessVfsDirectory], path: &str) -> u32 {
            let parent_path = path
                .rsplit_once('/')
                .map(|(parent, _)| parent)
                .unwrap_or("");
            directories
                .iter()
                .find(|directory| directory.path.eq_ignore_ascii_case(parent_path))
                .map(|directory| directory.dir_id)
                .unwrap_or(2)
        }
        let directories = [
            (30, ""),
            (31, "Titanic"),
            (32, "TITANIC"),
            (33, "Titanic/Data"),
            (34, "Spare/Data"),
            (35, "Spare/Caf\u{e9}"),
            (36, "Spare/CAF\u{c9}"),
            (37, "Spare/\u{2022}Folder"),
            (38, "Spare/Data"),
            (39, "Spare/Mac Roman \u{a5}/Sub"),
        ]
        .map(|(dir_id, path)| ProcessVfsDirectory {
            dir_id,
            parent_dir_id: 2,
            path: path.into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let index = process_vfs_parent_dir_index(&directories);
        let mut key = String::new();
        for path in [
            "Loose",
            "/Rooted",
            "titanic/File",
            "TITANIC/File",
            "Titanic/data/Clip",
            "spare/DATA/Saved",
            "Spare/Caf\u{e9}/Menu",
            "Spare/caf\u{e9}/Menu",
            "Spare/CAF\u{c9}/Menu",
            "Spare/Caf\u{c9}/Menu",
            "spare/\u{2022}folder/Item",
            "SPARE/MAC ROMAN \u{a5}/SUB/Item",
            "Spare/Mac Roman \u{a5}/Sub/",
            "Missing/File",
            "",
        ] {
            assert_eq!(
                process_vfs_parent_dir_id(&index, &mut key, path),
                linear_parent_dir_id(&directories, path),
                "{path:?}"
            );
        }
    }

    #[test]
    fn native_catalogue_preserves_recreated_file_after_pending_delete() {
        let mut state = ProcessFileSystemState::default();
        let path = "Pilots/Test Pilot";
        state.vfs_files.push(ProcessVfsFileRecord {
            path: path.into(),
            data: b"old".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: true,
        });
        state.publish_native_vfs_catalogue();
        // Native deletion already removes the canonical forks. Its notification
        // remains queued until the frontend persists filesystem changes.
        state.vfs_files.retain(|file| file.path != path);
        state.deleted_vfs_file_paths.push(path.into());
        state.vfs_files.push(ProcessVfsFileRecord {
            path: path.into(),
            data: b"replacement".to_vec().into(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: true,
        });
        state.with_resource_manager_mut(|resources| {
            resources.vfs_resource_files.push(ProcessVfsResourceFileRecord {
                path: path.into(),
                creator: u32::from_be_bytes(*b"TEST"),
                file_type: u32::from_be_bytes(*b"DATA"),
                finder_flags: 0,
                resource_len: 8,
                raw_data: Some(b"resource".to_vec().into()),
                map_attrs: 0,
                dirty: true,
            });
        });
        state.publish_native_vfs_catalogue();
        assert_eq!(state.vfs_resource_files.fork(path).unwrap(), b"resource");
        assert_eq!(state.vfs_files.len(), 1);
        assert_eq!(state.vfs_files[0].data, b"replacement");
        assert!(state.classic_vfs_metadata.contains_key(path));
        assert_eq!(state.deleted_vfs_file_paths, [path]);
    }

    #[test]
    fn deleting_recorded_file_preserves_unrecorded_open_fork_backing() {
        let mut state = ProcessFileSystemState::default();
        let removed = "System Folder/Control Panels/Unused";
        state.vfs_files.push(ProcessVfsFileRecord {
            path: removed.into(),
            data: Vec::new().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let backing = "\0rsrc-System Folder/Finder";
        state.vfs_files.data_forks.insert(backing.into(), b"fork".to_vec());

        state.remove_classic_vfs_path(removed);

        assert!(state.vfs_files.data_forks.get(removed).is_none());
        assert_eq!(state.vfs_files.data_forks.get(backing), Some(&b"fork".to_vec()[..]));
    }

    #[test]
    fn attached_resource_managers_share_state_while_clones_detach() {
        let context = ProcessContext::default();
        let mut native = SharedProcessFileSystem::default();
        let mut first = SharedProcessResourceManager::default();
        first
            .current_resource_file
            .with_mut(|current_file| *current_file = 7);
        first.with_mut(|resource_manager| {
            resource_manager
                .resource_backing_data
                .insert((7, *b"TEST", 128), b"before".to_vec());
        });
        let mut second = SharedProcessResourceManager::default();

        context.attach_resource_manager(&mut first);
        context.attach_resource_manager(&mut second);
        context.attach_file_system(&mut native);
        let detached = second.clone();
        assert_eq!(*second.current_resource_file, 7);
        second
            .current_resource_file
            .with_mut(|current_file| *current_file = 9);
        second.with_mut(|resource_manager| {
            resource_manager
                .resource_backing_data
                .get_mut(&(7, *b"TEST", 128))
                .unwrap()
                .extend_from_slice(b"-after");
            resource_manager
                .resident_resources
                .insert((7, *b"TEST", 128));
        });
        native.push_vfs_resource(ProcessVfsResourceRecord {
            ref_num: 7,
            path: "Shared".to_string(),
            res_type: u32::from_be_bytes(*b"TEST"),
            res_id: 128,
            name: b"Shared".to_vec(),
            data: b"native".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });

        assert!(first.ptr_eq(&second));
        assert_eq!(*first.current_resource_file, 9);
        assert_eq!(*native.current_resource_file, 9);
        assert_eq!(
            first
                .resource_backing_data
                .get(&(7, *b"TEST", 128))
                .unwrap(),
            b"before-after"
        );
        assert!(first.resident_resources.contains(&(7, *b"TEST", 128)));
        assert_eq!(first.vfs_resources[0].data, b"native");
        assert_eq!(
            detached
                .resource_backing_data
                .get(&(7, *b"TEST", 128))
                .unwrap(),
            b"before"
        );
        assert!(detached.resident_resources.is_empty());
        assert!(detached.vfs_resources.is_empty());
        assert_eq!(*detached.current_resource_file, 7);
    }

    #[test]
    fn resource_policy_handle_shares_across_adapters_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessResourceManager::default();
        classic.policy.set_res_load(false);
        let mut native = SharedProcessResourceManager::default();

        context.attach_resource_manager(&mut classic);
        context.attach_resource_manager(&mut native);
        let detached = native.policy.clone();

        assert!(classic.policy.ptr_eq(&native.policy));
        assert!(!classic.policy.ptr_eq(&detached));
        assert!(!native.policy.res_load());
        assert!(!native.policy.res_purge());

        native.policy.set_res_purge(true);
        assert!(classic.policy.res_purge());
        assert!(!detached.res_purge());

        detached.with_mut(|policy| {
            policy.set_res_load(true);
            policy.set_res_purge(true);
        });
        let detached_snapshot = detached.snapshot();
        assert!(detached_snapshot.res_load());
        assert!(detached_snapshot.res_purge());

        classic.policy.reset();
        assert!(classic.policy.is_pristine());
        assert!(native.policy.is_pristine());
        assert!(!detached.is_pristine());
    }

    #[test]
    fn attached_sound_managers_share_channels_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessSoundManager::default();
        classic.add_channel(crate::sound::SndChannel::new(0x2000, false));
        let mut native = SharedProcessSoundManager::default();

        context.attach_sound_manager(&mut classic);
        context.attach_sound_manager(&mut native);
        let detached = native.clone();

        native.set_sys_beep_volume(0x0080_0040);
        classic.add_channel(crate::sound::SndChannel::new(0x3000, false));
        native.play_file_buffer(
            0x4000,
            vec![0x80],
            crate::sound::OUTPUT_RATE << 16,
            Some((
                crate::callback_manager::CallbackTaskArchitecture::PowerPc,
                0x5000,
            )),
        );
        assert_eq!(classic.toggle_file_paused(0x4000), Some(true));
        assert_eq!(native.file_playback_paused(0x4000), Some(true));
        assert_eq!(detached.file_playback_paused(0x4000), None);
        assert_eq!(native.toggle_file_paused(0x4000), Some(false));
        native.mix_frame(1);
        native.with_mut(|manager| {
            manager.double_buffer_playbacks.push(
                crate::sound::ProcessSoundDoubleBufferPlayback {
                channel: 0x6000,
                header: 0x6100,
                buffers: [0x6200, 0x6300],
                callback: 0x6400,
                callback_architecture:
                    crate::callback_manager::CallbackTaskArchitecture::PowerPc,
                sample_rate_fixed: crate::sound::OUTPUT_RATE << 16,
                num_channels: 1,
                sample_size: 8,
                compression_id: 0,
                format: 0,
                packet_size: 0,
                current_buffer_index: 0,
                callback_pending_mask: 1,
                active: true,
                host_initialized: true,
                host_buffer_loaded: true,
                },
            );
            manager.pending_process_doublebacks.push(
                crate::sound::PendingProcessSoundDoubleBack {
                architecture: crate::callback_manager::CallbackTaskArchitecture::PowerPc,
                channel: 0x6000,
                header: 0x6100,
                exhausted_buffer: 0x6200,
                exhausted_buffer_index: 0,
                callback: 0x6400,
                tick: 12,
                instruction_count: 34,
                },
            );
        });
        let playback_snapshot = native.clone();
        classic.quiet_channel(0x6000);

        assert!(classic.ptr_eq(&native));
        assert_eq!(native.channels.len(), 3);
        assert_eq!(native.channels[0].guest_ptr, 0x2000);
        assert_eq!(classic.sys_beep_volume(), 0x0080_0040);
        assert!(matches!(
            classic.pending_sound_callbacks.as_slice(),
            [crate::sound::PendingSoundCallback::FileCompletion {
                architecture: crate::callback_manager::CallbackTaskArchitecture::PowerPc,
                callback_addr: 0x5000,
                chan_ptr: 0x4000,
            }]
        ));
        assert_eq!(detached.channels.len(), 1);
        assert!(detached.pending_sound_callbacks.is_empty());
        assert_eq!(detached.sys_beep_volume(), 0x0100_0100);
        assert!(!native.double_buffer_playbacks[0].active);
        assert!(!native.double_buffer_playbacks[0].host_buffer_loaded);
        assert!(classic.pending_process_doublebacks.is_empty());
        assert!(playback_snapshot.double_buffer_playbacks[0].active);
        assert!(playback_snapshot.double_buffer_playbacks[0].host_buffer_loaded);
        assert_eq!(playback_snapshot.pending_process_doublebacks.len(), 1);
    }

    #[test]
    fn attached_tick_states_share_wrapping_clock_while_snapshot_detaches() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessTickState::from_value(41);
        let mut classic_execution = ExecutionMenuViews::detached();
        let mut native = SharedProcessTickState::default();
        let mut native_execution = ExecutionMenuViews::detached();

        let plan = context
            .preflight_migrated_adoption(&classic, &classic_execution, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut classic, &mut classic_execution);
        let plan = context
            .preflight_migrated_adoption(&native, &native_execution, 41)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut native, &mut native_execution);
        let detached = native.detached_snapshot();

        assert!(classic.ptr_eq(&native));
        assert_eq!(classic.current_tick(), 41);
        native.advance_ticks(2);
        assert_eq!(classic.current_tick(), 43);
        assert_eq!(detached.current_tick(), 41);

        // A stale native slice may publish its old snapshot after a nested
        // callback has advanced the process clock. It must be ignored.
        native.publish_tick(42);
        assert_eq!(classic.current_tick(), 43);

        // Wrapping subtraction recognizes MAX -> zero as forward progress.
        native.set_tick(u32::MAX);
        assert_eq!(native.publish_tick(0), 0);
        assert_eq!(classic.current_tick(), 0);
    }

    #[test]
    fn conflicting_tick_attachment_preserves_both_detached_values() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessTickState::from_value(41);
        let mut classic_execution = ExecutionMenuViews::detached();
        let plan = context
            .preflight_migrated_adoption(&classic, &classic_execution, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut classic, &mut classic_execution);
        let native = SharedProcessTickState::from_value(42);
        let native_execution = ExecutionMenuViews::detached();

        assert!(matches!(
            context.preflight_migrated_adoption(&native, &native_execution, 41),
            Err(MigratedServiceConflict::Ticks)
        ));
        assert_eq!(classic.current_tick(), 41);
        assert_eq!(native.current_tick(), 42);
        assert!(!classic.ptr_eq(&native));
    }

    #[test]
    fn attached_event_queues_share_fifo_and_invalidation_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessEventQueue::default();
        classic.push_back(QueuedEvent {
            what: 1,
            message: 0x1111,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0,
        });
        let mut native = SharedProcessEventQueue::default();

        context.attach_event_queue(&mut classic);
        context.attach_event_queue(&mut native);
        let detached = native.clone();

        native.push_back(QueuedEvent {
            what: 2,
            message: 0x2222,
            when: 0,
            where_v: 30,
            where_h: 40,
            modifiers: 0,
        });
        classic.invalidate_menu_bar();

        assert!(classic.ptr_eq(&native));
        assert_eq!(classic.pop_front().unwrap().message, 0x1111);
        assert_eq!(native.front().unwrap().message, 0x2222);
        assert!(native.take_menu_bar_invalidation());
        assert_eq!(detached.len(), 1);
        assert_eq!(detached.front().unwrap().message, 0x1111);
        assert!(!detached.menu_bar_is_invalid());
    }

    #[test]
    fn attached_input_states_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessInputState::default();
        classic.set_mouse_position_for_test((12, 34));
        classic.set_key_map_byte_for_test(2, 0x40);
        let mut native = SharedProcessInputState::default();

        context.attach_input_state(&mut classic);
        context.attach_input_state(&mut native);
        let detached = native.clone();

        native.set_mouse_button_for_test(true);
        native.set_mouse_position_for_test((56, 78));
        assert!(native.press_caps_lock());
        native.arm_key_repeat(0x24, b'\r', 90);

        assert!(classic.ptr_eq(&native));
        assert_eq!(classic.mouse_position(), (56, 78));
        assert!(classic.mouse_button_pressed());
        assert_eq!(classic.key_map_snapshot()[2], 0x40);
        assert!(classic.caps_lock_physically_pressed());
        assert_eq!(classic.key_repeat().unwrap().next_tick(), 90);
        assert_eq!(detached.mouse_position(), (12, 34));
        assert!(!detached.mouse_button_pressed());
        assert!(!detached.caps_lock_physically_pressed());
        assert!(!detached.has_key_repeat());
    }

    #[test]
    fn attached_menu_tracking_is_immediate_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_tick = SharedProcessTickState::default();
        let mut classic = ExecutionMenuViews::detached();
        let _entry = classic.enter_test_menu();
        classic.set_menu_state(Some(crate::menu_manager::test_process_menu_tracking(0x1234)));
        let plan = context
            .preflight_migrated_adoption(&classic_tick, &classic, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut classic_tick, &mut classic);

        let mut native_tick = SharedProcessTickState::default();
        let mut native = ExecutionMenuViews::detached();
        let plan = context
            .preflight_migrated_adoption(&native_tick, &native, 0)
            .unwrap();
        context.commit_migrated_adoption(plan, &mut native_tick, &mut native);
        let detached = native.clone();

        classic
            .with_menu_state_mut(|tracking| tracking.highlighted_item = 4)
            .unwrap();

        assert!(classic.calls().ptr_eq(native.calls()));
        assert_eq!(native.menu().as_ref().unwrap().highlighted_item, 4);
        assert_eq!(detached.menu().as_ref().unwrap().highlighted_item, 1);
        assert_eq!(native.take_menu_state().unwrap().menu_handle, 0x1234);
        assert!(classic.menu().is_none());
        assert_eq!(detached.menu().as_ref().unwrap().menu_handle, 0x1234);
    }

    #[test]
    fn attached_window_lists_share_order_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessWindowList::from_value(vec![0x1000, 0x2000]);
        let mut native = SharedProcessWindowList::default();

        context.attach_window_list(&mut classic);
        context.attach_window_list(&mut native);
        let detached = native.clone();

        native.remove(1);
        native.insert(0, 0x3000);
        classic.push(0x4000);

        assert!(classic.ptr_eq(&native));
        assert_eq!(classic, [0x3000, 0x1000, 0x4000]);
        assert_eq!(native, [0x3000, 0x1000, 0x4000]);
        assert_eq!(detached, [0x1000, 0x2000]);
    }

    #[test]
    fn attached_window_classes_survive_reordering_and_clear_on_removal() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessWindowList::from_value(vec![0x1000, 0x2000]);
        let mut native = SharedProcessWindowList::default();
        context.attach_window_list(&mut classic);
        context.attach_window_list(&mut native);
        classic.set_window_class(0x1000, 5);
        native.set_window_class(0x2000, 13);
        let detached = native.clone();
        native.send_behind(0x1000, 0x2000);
        assert_eq!(classic.window_class(0x1000), Some(5));
        assert_eq!(classic.window_class(0x2000), Some(13));
        classic.remove_window(0x1000);
        assert_eq!(native.window_class(0x1000), None);
        assert_eq!(detached.window_class(0x1000), Some(5));
        native.insert(0, 0x1000);
        assert_eq!(classic.window_class(0x1000), None);
        native.clear();
        assert_eq!(classic.window_class(0x2000), None);
    }

    #[test]
    fn caller_dialog_private_storage_is_shared_but_snapshots_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessWindowList::from_value(vec![0x1000]);
        let mut native = SharedProcessWindowList::default();
        context.attach_window_list(&mut classic);
        context.attach_window_list(&mut native);
        assert_eq!(
            classic.set_caller_dialog_private_storage(0x1000, 0x3000),
            None
        );
        assert_eq!(native.dialog_private_address(0x1000, 172), 0x3002);
        assert_eq!(native.dialog_private_address(0x2000, 172), 0x20ac);
        let detached = native.clone();
        native.remove_window(0x1000);
        // CloseWindow is distinct from disposing the dialog record.
        assert!(classic.has_caller_dialog_private_storage(0x1000));
        assert_eq!(
            native.take_caller_dialog_private_storage(0x1000),
            Some(0x3000)
        );
        assert!(!classic.has_caller_dialog_private_storage(0x1000));
        assert_eq!(detached.dialog_private_address(0x1000, 216), 0x302e);
        assert_eq!(classic.dialog_private_address(0x1000, 216), 0x10d8);
    }

    #[test]
    fn process_window_list_encapsulation() {
        let list = SharedProcessWindowList::default();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.front_window(), None);

        list.push(0x1000);
        list.push(0x2000);
        list.push(0x3000);
        assert_eq!(list.len(), 3);
        assert_eq!(list.front_window(), Some(0x1000));
        assert!(list.contains_window(0x2000));
        assert!(!list.contains_window(0x9999));

        list.bring_to_front(0x3000);
        assert_eq!(list.windows(), vec![0x3000, 0x1000, 0x2000]);

        list.send_behind(0x3000, 0x1000);
        assert_eq!(list.windows(), vec![0x1000, 0x3000, 0x2000]);

        list.reorder(0x2000, 0, false);
        assert_eq!(list.windows(), vec![0x1000, 0x3000, 0x2000]);

        list.reorder(0x3000, 0, true);
        assert_eq!(list.windows(), vec![0x3000, 0x1000, 0x2000]);

        assert!(list.remove_window(0x1000));
        assert!(!list.remove_window(0x1000));
        assert_eq!(list.windows(), vec![0x3000, 0x2000]);

        list.clear();
        assert!(list.is_empty());
    }

    #[test]
    fn process_event_queue_encapsulation() {
        let queue = SharedProcessEventQueue::default();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
        assert!(queue.is_pristine());
        assert_eq!(queue.front(), None);
        assert_eq!(queue.back(), None);
        assert_eq!(queue.get(0), None);
        assert!(!queue.menu_bar_is_invalid());

        let ev1 = QueuedEvent {
            what: 1,
            message: 0x1000,
            when: 10,
            where_v: 20,
            where_h: 30,
            modifiers: 0,
        };
        let ev2 = QueuedEvent {
            what: 2,
            message: 0x2000,
            when: 20,
            where_v: 40,
            where_h: 50,
            modifiers: 0x0100,
        };
        let ev3 = QueuedEvent {
            what: 3,
            message: 0x3000,
            when: 30,
            where_v: 60,
            where_h: 70,
            modifiers: 0x0200,
        };

        queue.push_back(ev1);
        queue.push_back(ev2);
        queue.push_front(ev3);
        assert_eq!(queue.len(), 3);
        assert!(!queue.is_empty());
        assert!(!queue.is_pristine());
        assert_eq!(queue.front(), Some(ev3));
        assert_eq!(queue.back(), Some(ev2));
        assert_eq!(queue.get(0), Some(ev3));
        assert_eq!(queue.get(1), Some(ev1));
        assert_eq!(queue.get(2), Some(ev2));

        queue.invalidate_menu_bar();
        assert!(queue.menu_bar_is_invalid());

        let snapshot = queue.snapshot();
        assert_eq!(snapshot.len(), 3);
        assert!(snapshot.menu_bar_is_invalid());

        let collected: Vec<_> = queue.iter().collect();
        assert_eq!(collected, vec![ev3, ev1, ev2]);

        assert_eq!(queue.remove(1), Some(ev1));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.get(1), Some(ev2));

        queue.retain(|e| e.what != 3);
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.front(), Some(ev2));

        assert!(queue.take_menu_bar_invalidation());
        assert!(!queue.menu_bar_is_invalid());

        assert_eq!(queue.pop_front(), Some(ev2));
        assert!(queue.is_empty());
        assert!(queue.is_pristine());

        queue.push_back(ev1);
        assert_eq!(queue.pop_back_event(), Some(ev1));
        assert!(queue.is_empty());

        let mut other = EventQueue::default();
        other.push_back(ev2);
        other.invalidate_menu_bar();
        queue.merge(other);
        assert_eq!(queue.len(), 1);
        assert!(queue.menu_bar_is_invalid());

        let taken = queue.take();
        assert_eq!(taken.len(), 1);
        assert!(queue.is_empty());
        assert!(!queue.menu_bar_is_invalid());
    }

    #[test]
    fn attached_cursor_states_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessCursorState::default();
        let mut native = SharedProcessCursorState::default();
        context.attach_cursor_state(&mut classic);
        context.attach_cursor_state(&mut native);
        let detached = native.clone();
        let mut data = [0; 32];
        data[0] = 0x80;
        let mut mask = [0; 32];
        mask[0] = 0xc0;

        native.hide();
        classic.install(CursorImage::mono(data, mask, 3, 4));

        assert!(classic.ptr_eq(&native));
        assert_eq!(classic.level(), -1);
        assert!(!classic.visible());
        assert!(classic.visible_image().is_none());
        assert!(classic.has_image());
        assert_eq!(
            native.mono_parts().unwrap(),
            (data, mask, 3, 4)
        );
        assert_eq!(detached.level(), 0);
        assert!(detached.visible());
        assert!(detached.visible_image().is_some());
        assert_eq!(
            detached.mono_parts().unwrap(),
            crate::display::default_arrow_cursor()
        );
    }

    #[test]
    fn process_scrap_manager_owns_summary_serialization_and_flavor_selection() {
        let scrap = SharedProcessScrapState::default();
        scrap.zero();
        scrap.append_entry(*b"TEXT", b"one".to_vec());
        scrap.append_entry(*b"PICT", vec![0xaa, 0xbb]);
        scrap.append_entry(*b"TEXT", b"later".to_vec());

        let summary = scrap.summary();
        assert!(summary.initialized);
        assert!(summary.in_memory);
        assert_eq!(summary.count, 1);
        assert_eq!(summary.serialized_size, 36);
        assert!(summary.handle_dirty);
        assert_eq!(
            scrap.serialized_entries(),
            [
                b"TEXT".as_slice(),
                3u32.to_be_bytes().as_slice(),
                b"one\0".as_slice(),
                b"PICT".as_slice(),
                2u32.to_be_bytes().as_slice(),
                [0xaa, 0xbb].as_slice(),
                b"TEXT".as_slice(),
                5u32.to_be_bytes().as_slice(),
                b"later\0".as_slice(),
            ]
            .concat()
        );

        let text = scrap.flavor(*b"TEXT").unwrap();
        assert_eq!(text.data, b"one");
        assert_eq!(text.serialized_offset, 8);
        assert_eq!(text.payload_offset, 0);

        let picture = scrap.flavor(*b"PICT").unwrap();
        assert_eq!(picture.data, vec![0xaa, 0xbb]);
        assert_eq!(picture.serialized_offset, 20);
        assert_eq!(picture.payload_offset, 3);
        assert!(scrap.flavor(*b"snd ").is_none());
    }

    #[test]
    fn attached_scrap_states_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessScrapState::default();
        let mut native = SharedProcessScrapState::default();
        context.attach_scrap_state(&mut classic);
        classic.zero();
        classic.append_entry(*b"TEXT", b"shared".to_vec());
        context.attach_scrap_state(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert_eq!(native.flavor(*b"TEXT").unwrap().data, b"shared");

        detached.zero();
        detached.append_entry(*b"TEXT", b"detached".to_vec());
        assert!(!native.ptr_eq(&detached));
        assert_eq!(classic.flavor(*b"TEXT").unwrap().data, b"shared");
        assert_eq!(detached.flavor(*b"TEXT").unwrap().data, b"detached");
    }

    #[test]
    fn attached_text_edit_managers_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessTextEditManager::default();
        let mut native = SharedProcessTextEditManager::default();
        context.attach_text_edit_manager(&mut classic);
        classic.register(0x1000);
        classic.set_feature_bit(0x1000, 2, true);
        context.attach_text_edit_manager(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert_eq!(native.handles(), vec![0x1000]);
        assert!(native.feature_bit(0x1000, 2));

        detached.register(0x2000);
        detached.set_feature_bit(0x2000, 3, true);
        assert!(!native.ptr_eq(&detached));
        assert_eq!(classic.handles(), vec![0x1000]);
        assert!(!classic.feature_bit(0x2000, 3));
        assert_eq!(detached.handles(), vec![0x1000, 0x2000]);
        assert!(detached.feature_bit(0x2000, 3));
    }

    #[test]
    fn attached_control_managers_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessControlManager::default();
        let mut native = SharedProcessControlManager::default();
        context.attach_control_manager(&mut classic);
        classic.register(0x1000, 0x2000, 16, 100);
        classic.set_popup_title_width(0x2000, 75);
        context.attach_control_manager(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert_eq!(native.proc_id(0x2000), 16);
        assert_eq!(native.popup_title_width(0x2000, 0), 75);

        detached.set_proc_id(0x2000, 32);
        detached.set_popup_title_width(0x2000, 120);
        assert!(!native.ptr_eq(&detached));
        assert_eq!(classic.proc_id(0x2000), 16);
        assert_eq!(classic.popup_title_width(0x2000, 0), 75);
        assert_eq!(detached.proc_id(0x2000), 32);
        assert_eq!(detached.popup_title_width(0x2000, 0), 120);
    }

    #[test]
    fn attached_list_managers_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessListManager::default();
        let mut native = SharedProcessListManager::default();
        context.attach_list_manager(&mut classic);
        classic.insert_record(
            0x1000,
            crate::list_manager::ProcessListRecord {
                handle: 0x1000,
                cells_handle: 0x2000,
                view_rect: (0, 0, 40, 100),
                data_bounds: (0, 0, 2, 1),
                cell_size: (20, 100),
                visible: (0, 0, 2, 1),
                port: 0,
                draw_enabled: true,
                active: true,
                cells: [((0, 0), b"Test".to_vec())].into(),
                selected: [(0, 0)].into(),
                last_click: (0, 0),
                last_click_tick: 10,
                definition: 0,
                definition_messages: Default::default(),
            },
        );
        context.attach_list_manager(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert!(native.contains_handle(0x1000));
        assert_eq!(
            native
                .with_record_ref(0x1000, |rec| rec.cells.get(&(0, 0)).cloned())
                .flatten(),
            Some(b"Test".to_vec())
        );

        detached.with_record_mut(0x1000, |rec| {
            rec.cells.insert((0, 0), b"Detached".to_vec());
        });
        assert!(!native.ptr_eq(&detached));
        assert_eq!(
            classic
                .with_record_ref(0x1000, |rec| rec.cells.get(&(0, 0)).cloned())
                .flatten(),
            Some(b"Test".to_vec())
        );
        assert_eq!(
            detached
                .with_record_ref(0x1000, |rec| rec.cells.get(&(0, 0)).cloned())
                .flatten(),
            Some(b"Detached".to_vec())
        );
    }

    #[test]
    fn drag_managers_share_only_within_explicitly_attached_process() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessDragManager::default();
        let mut native = SharedProcessDragManager::default();
        context.attach_drag_manager(&mut classic);
        context.attach_drag_manager(&mut native);
        assert!(classic.ptr_eq(&native));
        let reference = classic.with_mut(|manager| manager.new_drag().unwrap());
        native.with_mut(|manager| manager.get_mut(reference).unwrap().attributes = 7);
        assert_eq!(classic.with_ref(|manager| manager.get(reference).unwrap().attributes), 7);
        let detached = native.clone();
        detached.with_mut(|manager| manager.get_mut(reference).unwrap().attributes = 9);
        assert_eq!(native.with_ref(|manager| manager.get(reference).unwrap().attributes), 7);
        let mut other = SharedProcessDragManager::default();
        ProcessContext::default().attach_drag_manager(&mut other);
        assert!(!native.ptr_eq(&other));
        assert!(other.with_ref(|manager| manager.get(reference).is_err()));
        classic.with_mut(|manager| manager.dispose(reference).unwrap());
        assert!(native.with_ref(|manager| manager.get(reference).is_err()));
        assert_eq!(detached.with_ref(|manager| manager.get(reference).unwrap().attributes), 9);
    }

    #[test]
    fn attached_collection_managers_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessCollectionManager::default();
        let mut native = SharedProcessCollectionManager::default();
        context.attach_collection_manager(&mut classic);
        assert!(classic.is_pristine());
        let collection = classic.with_mut(|manager| manager.new_collection());
        assert_eq!(
            classic.with_mut(|manager| {
                manager.add_item(collection, u32::from_be_bytes(*b"test"), 1, b"shared".to_vec())
            }),
            0
        );
        assert!(!classic.is_pristine());
        context.attach_collection_manager(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert_eq!(
            native.with_ref(|manager| {
                manager
                    .item_by_key(collection, u32::from_be_bytes(*b"test"), 1)
                    .map(|(_, item)| item.data.clone())
            }),
            Some(b"shared".to_vec())
        );

        assert_eq!(
            detached.with_mut(|manager| {
                manager.add_item(collection, u32::from_be_bytes(*b"more"), 2, Vec::new())
            }),
            0
        );
        assert!(!native.ptr_eq(&detached));
        assert_eq!(native.with_ref(|manager| manager.item_count(collection)), 1);
        assert_eq!(detached.with_ref(|manager| manager.item_count(collection)), 2);
    }

    #[test]
    fn process_dialog_text_encapsulation() {
        let text = SharedProcessDialogText::default();
        assert!(text.is_empty());
        assert!(text.is_pristine());
        assert_eq!(text.len(), 4);
        assert_eq!(text.slot(0), Some(Vec::new()));
        assert_eq!(text.slot(3), Some(Vec::new()));
        assert_eq!(text.slot(4), None);

        text.set_slot(0, b"alpha".to_vec());
        text.set_slot(1, b"bravo".to_vec());
        assert!(!text.is_empty());
        assert!(!text.is_pristine());
        assert_eq!(text.slot(0), Some(b"alpha".to_vec()));
        assert_eq!(text.slot(1), Some(b"bravo".to_vec()));
        assert_eq!(text.slot(2), Some(Vec::new()));
        assert_eq!(text.slot(3), Some(Vec::new()));

        let snapshot = text.snapshot();
        assert_eq!(snapshot[0], b"alpha");
        assert_eq!(snapshot[1], b"bravo");

        text.clear();
        assert!(text.is_empty());
        assert!(text.is_pristine());

        let new_slots = [
            b"one".to_vec(),
            b"two".to_vec(),
            b"three".to_vec(),
            b"four".to_vec(),
        ];
        text.set_slots(new_slots.clone());
        assert_eq!(text, new_slots);
        assert_eq!(text.slot(0), Some(b"one".to_vec()));
        assert_eq!(text.slot(3), Some(b"four".to_vec()));

        let from_val = SharedProcessDialogText::from_value(new_slots);
        assert_eq!(from_val.slot(2), Some(b"three".to_vec()));
    }

    #[test]
    fn attached_dialog_texts_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessDialogText::default();
        let mut native = SharedProcessDialogText::default();
        context.attach_dialog_text(&mut classic);
        classic.set_slot(0, b"Classic".to_vec());
        context.attach_dialog_text(&mut native);
        let detached = native.clone();

        assert!(classic.ptr_eq(&native));
        assert!(context.dialog_text().ptr_eq(&classic));
        assert_eq!(native.slot(0), Some(b"Classic".to_vec()));
        assert_eq!(context.dialog_text().slot(0), Some(b"Classic".to_vec()));

        detached.set_slot(0, b"Detached".to_vec());
        assert!(!native.ptr_eq(&detached));
        assert_eq!(classic.slot(0), Some(b"Classic".to_vec()));
        assert_eq!(native.slot(0), Some(b"Classic".to_vec()));
        assert_eq!(context.dialog_text().slot(0), Some(b"Classic".to_vec()));
        assert_eq!(detached.slot(0), Some(b"Detached".to_vec()));

        native.set_slot(1, b"Shared".to_vec());
        assert_eq!(classic.slot(1), Some(b"Shared".to_vec()));
        assert_eq!(context.dialog_text().slot(1), Some(b"Shared".to_vec()));
        assert_eq!(detached.slot(1), Some(Vec::new()));
    }

    #[test]
    fn process_display_gamma_encapsulation() {
        let gamma = SharedProcessDisplayGamma::default();
        assert!(gamma.is_pristine());
        assert!(!gamma.is_explicit());
        assert_eq!(gamma.table(), default_display_gamma());

        let mut custom = [[0u8; 256]; 3];
        custom[0][1] = 42;
        gamma.set_implicit(custom);
        assert!(!gamma.is_explicit());
        assert_eq!(gamma.table(), custom);

        let mut explicit_table = [[1u8; 256]; 3];
        explicit_table[1][2] = 99;
        gamma.install(explicit_table);
        assert!(gamma.is_explicit());
        assert!(!gamma.is_pristine());
        assert_eq!(gamma.table(), explicit_table);

        // set_implicit must not overwrite an explicit table
        gamma.set_implicit(custom);
        assert_eq!(gamma.table(), explicit_table);

        let snapshot = gamma.snapshot();
        assert!(snapshot.explicit);
        assert_eq!(snapshot.table, explicit_table);

        let from_val = SharedProcessDisplayGamma::from_value(snapshot);
        assert!(from_val.is_explicit());
        assert_eq!(from_val.table(), explicit_table);
    }

    #[test]
    fn process_display_clut_encapsulation() {
        let clut = SharedProcessDisplayClut::default();
        assert!(clut.is_pristine());
        assert_eq!(*clut, standard_mac_8bpp_clut());

        let zero_clut = SharedProcessDisplayClut::from_value([[0u16; 3]; 256]);
        assert!(zero_clut.is_pristine());

        clut.set_entry(1, [1000, 2000, 3000]);
        assert!(!clut.is_pristine());
        assert_eq!(clut[1], [1000, 2000, 3000]);

        let custom = [[500u16; 3]; 256];
        clut.replace(custom);
        assert!(!clut.is_pristine());
        assert_eq!(clut, custom);
        assert_eq!(&clut, &custom);
        assert_eq!(custom, clut);
        assert_eq!(&custom, &clut);

        clut.fill([777, 888, 999]);
        assert_eq!(clut[0], [777, 888, 999]);
        assert_eq!(clut[255], [777, 888, 999]);

        let shared = clut.shared_handle();
        assert!(clut.ptr_eq(&shared));
    }

    #[test]
    fn attached_display_cluts_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_device = SharedProcessDisplayClut::default();
        let mut classic_color = SharedProcessDisplayClut::default();
        let mut classic_gamma = SharedProcessDisplayGamma::default();
        let mut native_device = SharedProcessDisplayClut::default();
        let mut native_color = SharedProcessDisplayClut::default();
        let mut native_gamma = SharedProcessDisplayGamma::default();

        assert!(classic_device.is_pristine());
        assert!(classic_color.is_pristine());

        context.attach_display_color_state(
            &mut classic_device,
            &mut classic_color,
            &mut classic_gamma,
        );

        classic_device.set_entry(1, [1000, 2000, 3000]);
        classic_color.set_entry(2, [4000, 5000, 6000]);
        assert!(!classic_device.is_pristine());
        assert!(!classic_color.is_pristine());

        context.attach_display_color_state(
            &mut native_device,
            &mut native_color,
            &mut native_gamma,
        );
        let detached = native_device.clone();

        assert!(classic_device.ptr_eq(&native_device));
        assert!(classic_color.ptr_eq(&native_color));
        assert_eq!(native_device[1], [1000, 2000, 3000]);
        assert_eq!(native_color[2], [4000, 5000, 6000]);

        detached.set_entry(1, [9999, 9999, 9999]);
        assert!(!native_device.ptr_eq(&detached));
        assert_eq!(native_device[1], [1000, 2000, 3000]);
        assert_eq!(detached[1], [9999, 9999, 9999]);
    }

    #[test]
    fn attached_display_gammas_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_device = SharedProcessDisplayClut::default();
        let mut classic_color = SharedProcessDisplayClut::default();
        let mut classic_gamma = SharedProcessDisplayGamma::default();
        let mut native_device = SharedProcessDisplayClut::default();
        let mut native_color = SharedProcessDisplayClut::default();
        let mut native_gamma = SharedProcessDisplayGamma::default();

        context.attach_display_color_state(
            &mut classic_device,
            &mut classic_color,
            &mut classic_gamma,
        );
        let mut custom = [[10u8; 256]; 3];
        custom[0][0] = 77;
        classic_gamma.install(custom);

        context.attach_display_color_state(
            &mut native_device,
            &mut native_color,
            &mut native_gamma,
        );
        let detached = native_gamma.clone();

        assert!(classic_gamma.ptr_eq(&native_gamma));
        assert!(context.display_gamma().ptr_eq(&classic_gamma));
        assert_eq!(native_gamma.table(), custom);
        assert_eq!(context.display_gamma().table(), custom);
        assert!(native_gamma.is_explicit());

        let detached_table = [[20u8; 256]; 3];
        detached.install(detached_table);
        assert!(!native_gamma.ptr_eq(&detached));
        assert_eq!(classic_gamma.table(), custom);
        assert_eq!(native_gamma.table(), custom);
        assert_eq!(context.display_gamma().table(), custom);
        assert_eq!(detached.table(), detached_table);

        let shared_table = [[30u8; 256]; 3];
        native_gamma.install(shared_table);
        assert_eq!(classic_gamma.table(), shared_table);
        assert_eq!(context.display_gamma().table(), shared_table);
        assert_eq!(detached.table(), detached_table);
    }

    #[test]
    fn process_callback_scheduling_encapsulation() {
        let scheduling = SharedProcessCallbackScheduling::default();
        assert!(scheduling.is_pristine());
        assert_eq!(scheduling.current_subtick(), 0);
        assert_eq!(scheduling.system_vbl_queue_anchor(), 0);
        assert_eq!(scheduling.primary_vbl_slot(), 0);
        assert_eq!(scheduling.extended_wakeup(0x1000), None);

        scheduling.set_current_subtick(100_000_000);
        assert_eq!(scheduling.current_subtick(), 100_000_000);
        assert!(!scheduling.is_pristine());

        assert_eq!(
            scheduling.advance_current_subtick_min(50_000_000),
            100_000_000
        );
        assert_eq!(
            scheduling.advance_current_subtick_min(150_000_000),
            150_000_000
        );
        assert_eq!(scheduling.current_subtick(), 150_000_000);

        scheduling.set_extended_wakeup(0x1000, 150_500_000);
        assert_eq!(scheduling.extended_wakeup(0x1000), Some(150_500_000));
        assert_eq!(
            scheduling.remove_extended_wakeup(0x1000),
            Some(150_500_000)
        );
        assert_eq!(scheduling.extended_wakeup(0x1000), None);

        scheduling.set_system_vbl_queue_anchor(0x2000);
        assert_eq!(scheduling.system_vbl_queue_anchor(), 0x2000);

        scheduling.set_primary_vbl_slot(7);
        assert_eq!(scheduling.primary_vbl_slot(), 7);

        let snapshot = scheduling.snapshot();
        assert_eq!(snapshot.current_subtick, 150_000_000);
        assert_eq!(snapshot.system_vbl_queue_anchor, 0x2000);
        assert_eq!(snapshot.primary_vbl_slot, 7);

        let from_val = SharedProcessCallbackScheduling::from_value(snapshot);
        assert_eq!(from_val.current_subtick(), 150_000_000);
        assert_eq!(from_val.system_vbl_queue_anchor(), 0x2000);
        assert_eq!(from_val.primary_vbl_slot(), 7);

        scheduling.reset();
        assert!(scheduling.is_pristine());
        assert_eq!(scheduling.current_subtick(), 0);
        assert_eq!(scheduling.system_vbl_queue_anchor(), 0);
        assert_eq!(scheduling.primary_vbl_slot(), 0);
    }

    #[test]
    fn attached_callback_schedulings_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_timers = SharedProcessTimerTasks::default();
        let mut classic_vbls = SharedProcessVblTasks::default();
        let mut classic_sched = SharedProcessCallbackScheduling::default();
        let mut native_timers = SharedProcessTimerTasks::default();
        let mut native_vbls = SharedProcessVblTasks::default();
        let mut native_sched = SharedProcessCallbackScheduling::default();

        context.attach_callback_tasks(
            &mut classic_timers,
            &mut classic_vbls,
            &mut classic_sched,
        );
        classic_sched.set_current_subtick(100_000_000);
        classic_sched.set_primary_vbl_slot(5);
        classic_sched.set_system_vbl_queue_anchor(0x3000);
        classic_sched.set_extended_wakeup(0x1000, 100_500_000);

        context.attach_callback_tasks(
            &mut native_timers,
            &mut native_vbls,
            &mut native_sched,
        );
        let detached = native_sched.clone();

        assert!(classic_sched.ptr_eq(&native_sched));
        assert!(context.callback_scheduling().ptr_eq(&classic_sched));
        assert_eq!(native_sched.current_subtick(), 100_000_000);
        assert_eq!(native_sched.primary_vbl_slot(), 5);
        assert_eq!(native_sched.system_vbl_queue_anchor(), 0x3000);
        assert_eq!(native_sched.extended_wakeup(0x1000), Some(100_500_000));

        detached.set_primary_vbl_slot(11);
        assert!(!native_sched.ptr_eq(&detached));
        assert_eq!(classic_sched.primary_vbl_slot(), 5);
        assert_eq!(native_sched.primary_vbl_slot(), 5);
        assert_eq!(context.callback_scheduling().primary_vbl_slot(), 5);
        assert_eq!(detached.primary_vbl_slot(), 11);

        native_sched.set_primary_vbl_slot(8);
        assert_eq!(classic_sched.primary_vbl_slot(), 8);
        assert_eq!(context.callback_scheduling().primary_vbl_slot(), 8);
        assert_eq!(detached.primary_vbl_slot(), 11);
    }

    #[test]
    fn process_quickdraw_error_encapsulation() {
        let error = SharedProcessQuickDrawError::default();
        assert!(error.is_pristine());
        assert_eq!(*error, 0);
        assert_eq!(error.get(), 0);
        assert!(error.is_ok());
        assert!(!error.is_err());
        assert_eq!(error, 0);
        assert_eq!(&error, &0);
        assert_eq!(0, error);
        assert_eq!(&0, &error);
        assert_eq!(format!("{}", error), "0");

        error.set(-108); // memFullErr
        assert!(!error.is_pristine());
        assert_eq!(*error, -108);
        assert_eq!(error.get(), -108);
        assert!(!error.is_ok());
        assert!(error.is_err());
        assert_eq!(error, -108);
        assert_eq!(0, SharedProcessQuickDrawError::from_value(0));

        let prev = error.replace(-145); // cResErr
        assert_eq!(prev, -108);
        assert_eq!(*error, -145);

        error.clear();
        assert!(error.is_pristine());
        assert_eq!(*error, 0);

        let handle = error.shared_handle();
        assert!(error.ptr_eq(&handle));
        handle.set(-50); // paramErr
        assert_eq!(error.get(), -50);
    }

    #[test]
    fn attached_quickdraw_errors_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut adapter = SharedProcessQuickDrawError::default();
        assert!(adapter.is_pristine());

        context.attach_quickdraw_error(&mut adapter);
        assert!(adapter.ptr_eq(context.quickdraw_error()));

        // Shared mutation across process context and adapter
        adapter.set(-145);
        assert_eq!(*context.quickdraw_error(), -145);
        assert_eq!(*adapter, -145);

        // Cloning detaches
        let detached = adapter.clone();
        assert!(!detached.ptr_eq(&adapter));
        assert_eq!(*detached, -145);

        detached.set(-108);
        assert_eq!(*detached, -108);
        assert_eq!(*adapter, -145);
        assert_eq!(*context.quickdraw_error(), -145);
    }

    #[test]
    fn process_quickdraw_op_colors_encapsulation() {
        let op_colors = SharedProcessQuickDrawOpColors::default();
        assert!(op_colors.is_pristine());
        assert!(op_colors.is_empty());
        assert_eq!(op_colors.len(), 0);
        assert_eq!(op_colors.quickdraw_op_color(0x1000), None);

        op_colors.set_quickdraw_op_color(0x1000, (0x1234, 0x5678, 0x9abc));
        assert!(!op_colors.is_pristine());
        assert!(!op_colors.is_empty());
        assert_eq!(op_colors.len(), 1);
        assert_eq!(op_colors.quickdraw_op_color(0x1000), Some((0x1234, 0x5678, 0x9abc)));

        let handle = op_colors.shared_handle();
        assert!(op_colors.ptr_eq(&handle));
        handle.set_quickdraw_op_color(0x2000, (0x1111, 0x2222, 0x3333));
        assert_eq!(op_colors.len(), 2);
        assert_eq!(op_colors.quickdraw_op_color(0x2000), Some((0x1111, 0x2222, 0x3333)));

        op_colors.remove_quickdraw_op_color(0x1000);
        assert_eq!(op_colors.len(), 1);
        assert_eq!(op_colors.quickdraw_op_color(0x1000), None);
        assert_eq!(op_colors.quickdraw_op_color(0x2000), Some((0x1111, 0x2222, 0x3333)));

        op_colors.clear();
        assert!(op_colors.is_pristine());
        assert!(op_colors.is_empty());
        assert_eq!(op_colors.len(), 0);
    }

    #[test]
    fn attached_quickdraw_op_colors_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut adapter = SharedProcessQuickDrawOpColors::default();
        assert!(adapter.is_pristine());

        context.attach_quickdraw_op_colors(&mut adapter);
        assert!(adapter.ptr_eq(context.quickdraw_op_colors()));

        // Shared mutation across process context and adapter
        adapter.set_quickdraw_op_color(0x1000, (0xaaaa, 0xbbbb, 0xcccc));
        assert_eq!(
            context.quickdraw_op_colors().quickdraw_op_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
        assert_eq!(
            adapter.quickdraw_op_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );

        // Cloning detaches
        let detached = adapter.clone();
        assert!(!detached.ptr_eq(&adapter));
        assert_eq!(
            detached.quickdraw_op_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );

        detached.set_quickdraw_op_color(0x1000, (0x1111, 0x2222, 0x3333));
        assert_eq!(
            detached.quickdraw_op_color(0x1000),
            Some((0x1111, 0x2222, 0x3333))
        );
        assert_eq!(
            adapter.quickdraw_op_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
        assert_eq!(
            context.quickdraw_op_colors().quickdraw_op_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
    }

    #[test]
    fn process_quickdraw_hilite_colors_encapsulation() {
        let hilite_colors = SharedProcessQuickDrawHiliteColors::default();
        assert!(hilite_colors.is_pristine());
        assert!(hilite_colors.is_empty());
        assert_eq!(hilite_colors.len(), 0);
        assert_eq!(hilite_colors.quickdraw_hilite_color(0x1000), None);

        hilite_colors.set_quickdraw_hilite_color(0x1000, (0x1234, 0x5678, 0x9abc));
        assert!(!hilite_colors.is_pristine());
        assert!(!hilite_colors.is_empty());
        assert_eq!(hilite_colors.len(), 1);
        assert_eq!(
            hilite_colors.quickdraw_hilite_color(0x1000),
            Some((0x1234, 0x5678, 0x9abc))
        );

        let handle = hilite_colors.shared_handle();
        assert!(hilite_colors.ptr_eq(&handle));
        handle.set_quickdraw_hilite_color(0x2000, (0x1111, 0x2222, 0x3333));
        assert_eq!(hilite_colors.len(), 2);
        assert_eq!(
            hilite_colors.quickdraw_hilite_color(0x2000),
            Some((0x1111, 0x2222, 0x3333))
        );

        hilite_colors.remove_quickdraw_hilite_color(0x1000);
        assert_eq!(hilite_colors.len(), 1);
        assert_eq!(hilite_colors.quickdraw_hilite_color(0x1000), None);
        assert_eq!(
            hilite_colors.quickdraw_hilite_color(0x2000),
            Some((0x1111, 0x2222, 0x3333))
        );

        hilite_colors.clear();
        assert!(hilite_colors.is_pristine());
        assert!(hilite_colors.is_empty());
        assert_eq!(hilite_colors.len(), 0);
    }

    #[test]
    fn attached_quickdraw_hilite_colors_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut adapter = SharedProcessQuickDrawHiliteColors::default();
        assert!(adapter.is_pristine());

        context.attach_quickdraw_hilite_colors(&mut adapter);
        assert!(adapter.ptr_eq(context.quickdraw_hilite_colors()));

        // Shared mutation across process context and adapter
        adapter.set_quickdraw_hilite_color(0x1000, (0xaaaa, 0xbbbb, 0xcccc));
        assert_eq!(
            context.quickdraw_hilite_colors().quickdraw_hilite_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
        assert_eq!(
            adapter.quickdraw_hilite_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );

        // Cloning detaches
        let detached = adapter.clone();
        assert!(!detached.ptr_eq(&adapter));
        assert_eq!(
            detached.quickdraw_hilite_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );

        detached.set_quickdraw_hilite_color(0x1000, (0x1111, 0x2222, 0x3333));
        assert_eq!(
            detached.quickdraw_hilite_color(0x1000),
            Some((0x1111, 0x2222, 0x3333))
        );
        assert_eq!(
            adapter.quickdraw_hilite_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
        assert_eq!(
            context.quickdraw_hilite_colors().quickdraw_hilite_color(0x1000),
            Some((0xaaaa, 0xbbbb, 0xcccc))
        );
    }

    #[test]
    fn process_quickdraw_pixel_states_encapsulation() {
        let pixel_states = SharedProcessQuickDrawPixelStates::default();
        assert!(pixel_states.is_pristine());
        assert!(pixel_states.is_empty());
        assert_eq!(pixel_states.len(), 0);
        assert_eq!(pixel_states.quickdraw_pixel_state(0x1000), 0);
        assert!(!pixel_states.has_quickdraw_pixel_state(0x1000));

        pixel_states.set_quickdraw_pixel_state(0x1000, 0x88);
        assert!(!pixel_states.is_pristine());
        assert!(!pixel_states.is_empty());
        assert_eq!(pixel_states.len(), 1);
        assert_eq!(pixel_states.quickdraw_pixel_state(0x1000), 0x88);
        assert!(pixel_states.has_quickdraw_pixel_state(0x1000));

        let handle = pixel_states.shared_handle();
        assert!(pixel_states.ptr_eq(&handle));
        handle.set_quickdraw_pixel_state(0x2000, 0x48);
        assert_eq!(pixel_states.len(), 2);
        assert_eq!(pixel_states.quickdraw_pixel_state(0x2000), 0x48);

        let removed = pixel_states.remove_quickdraw_pixel_state(0x1000);
        assert_eq!(removed, Some(0x88));
        assert_eq!(pixel_states.len(), 1);
        assert_eq!(pixel_states.quickdraw_pixel_state(0x1000), 0);
        assert!(!pixel_states.has_quickdraw_pixel_state(0x1000));
        assert_eq!(pixel_states.quickdraw_pixel_state(0x2000), 0x48);

        pixel_states.clear();
        assert!(pixel_states.is_pristine());
        assert!(pixel_states.is_empty());
        assert_eq!(pixel_states.len(), 0);
    }

    #[test]
    fn attached_quickdraw_pixel_states_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut adapter = SharedProcessQuickDrawPixelStates::default();
        assert!(adapter.is_pristine());

        context.attach_quickdraw_pixel_states(&mut adapter);
        assert!(adapter.ptr_eq(context.quickdraw_pixel_states()));

        // Shared mutation across process context and adapter
        adapter.set_quickdraw_pixel_state(0x1000, 0xc8);
        assert_eq!(
            context.quickdraw_pixel_states().quickdraw_pixel_state(0x1000),
            0xc8
        );
        assert_eq!(
            adapter.quickdraw_pixel_state(0x1000),
            0xc8
        );

        // Cloning detaches
        let detached = adapter.clone();
        assert!(!detached.ptr_eq(&adapter));
        assert_eq!(
            detached.quickdraw_pixel_state(0x1000),
            0xc8
        );

        detached.set_quickdraw_pixel_state(0x1000, 0x88);
        assert_eq!(
            detached.quickdraw_pixel_state(0x1000),
            0x88
        );
        assert_eq!(
            adapter.quickdraw_pixel_state(0x1000),
            0xc8
        );
        assert_eq!(
            context.quickdraw_pixel_states().quickdraw_pixel_state(0x1000),
            0xc8
        );
    }

    #[test]
    fn process_resource_manager_encapsulation() {
        let manager = SharedProcessResourceManager::default();
        assert!(manager.is_pristine());
        assert_eq!(*manager.current_resource_file, 0);
        assert!(manager.policy.is_pristine());

        let handle = manager.shared_handle();
        assert!(manager.ptr_eq(&handle));

        manager
            .current_resource_file
            .with_mut(|current_file| *current_file = 12);
        assert!(!manager.is_pristine());
        assert_eq!(*manager.current_resource_file, 12);
        assert_eq!(*handle.current_resource_file, 12);

        let detached = manager.clone();
        assert!(!manager.ptr_eq(&detached));
        assert_eq!(*detached.current_resource_file, 12);

        detached
            .current_resource_file
            .with_mut(|current_file| *current_file = 15);
        assert_eq!(*detached.current_resource_file, 15);
        assert_eq!(*manager.current_resource_file, 12);
    }

    #[test]
    fn process_timer_tasks_encapsulation() {
        let tasks = SharedProcessTimerTasks::default();
        assert!(tasks.is_pristine());
        assert!(tasks.is_empty());
        assert_eq!(tasks.len(), 0);
        assert_eq!(tasks.snapshot(), Vec::new());

        let task = ProcessTimerTask {
            task_ptr: 0x4000,
            architecture: CallbackTaskArchitecture::PowerPc,
            extended: true,
            callback: 0x5000,
            active: true,
            fire_at_tick: 42,
            fire_at_subtick: 42_000_000,
            last_fired_tick: None,
        };
        tasks.push(task);

        assert!(!tasks.is_pristine());
        assert!(!tasks.is_empty());
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0], task);
        assert_eq!(tasks.first(), Some(&task));
        assert_eq!(tasks.snapshot(), vec![task]);

        let second_task = ProcessTimerTask {
            task_ptr: 0x4020,
            architecture: CallbackTaskArchitecture::M68k,
            extended: false,
            callback: 0x6000,
            active: false,
            fire_at_tick: 100,
            fire_at_subtick: 100_000_000,
            last_fired_tick: Some(50),
        };
        tasks.extend(std::iter::once(second_task));
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[1], second_task);

        tasks.clear();
        assert!(tasks.is_pristine());
        assert!(tasks.is_empty());
        assert_eq!(tasks.len(), 0);
    }

    #[test]
    fn attached_timer_tasks_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessTimerTasks::default();
        let mut native = SharedProcessTimerTasks::default();

        context.attach_timer_tasks(&mut classic);
        context.attach_timer_tasks(&mut native);

        assert!(classic.ptr_eq(&native));
        assert!(classic.ptr_eq(context.timer_tasks()));

        let task = ProcessTimerTask {
            task_ptr: 0x1234,
            architecture: CallbackTaskArchitecture::M68k,
            extended: false,
            callback: 0x5678,
            active: true,
            fire_at_tick: 10,
            fire_at_subtick: 10_000_000,
            last_fired_tick: None,
        };
        classic.push(task);

        assert_eq!(native.len(), 1);
        assert_eq!(native[0], task);
        assert_eq!(context.timer_tasks().len(), 1);

        let detached = native.clone();
        assert!(!detached.ptr_eq(&native));
        assert_eq!(detached.len(), 1);

        detached.clear();
        assert!(detached.is_empty());
        assert_eq!(native.len(), 1);
        assert_eq!(classic.len(), 1);
        assert_eq!(context.timer_tasks().len(), 1);
    }

    #[test]
    fn process_vbl_tasks_encapsulation() {
        let tasks = SharedProcessVblTasks::default();
        assert!(tasks.is_pristine());
        assert!(tasks.is_empty());
        assert_eq!(tasks.len(), 0);
        assert_eq!(tasks.snapshot(), Vec::new());

        let task = ProcessVblTask {
            task_ptr: 0x4000,
            architecture: CallbackTaskArchitecture::PowerPc,
            slot: Some(2),
            pending: true,
        };
        tasks.push(task);

        assert!(!tasks.is_pristine());
        assert!(!tasks.is_empty());
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0], task);
        assert_eq!(tasks.first(), Some(&task));
        assert_eq!(tasks.snapshot(), vec![task]);

        let second_task = ProcessVblTask {
            task_ptr: 0x4020,
            architecture: CallbackTaskArchitecture::M68k,
            slot: None,
            pending: false,
        };
        tasks.extend(std::iter::once(second_task));
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[1], second_task);

        tasks.clear();
        assert!(tasks.is_pristine());
        assert!(tasks.is_empty());
        assert_eq!(tasks.len(), 0);
    }

    #[test]
    fn attached_vbl_tasks_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessVblTasks::default();
        let mut native = SharedProcessVblTasks::default();

        context.attach_vbl_tasks(&mut classic);
        context.attach_vbl_tasks(&mut native);

        assert!(classic.ptr_eq(&native));
        assert!(classic.ptr_eq(context.vbl_tasks()));

        let task = ProcessVblTask {
            task_ptr: 0x1234,
            architecture: CallbackTaskArchitecture::M68k,
            slot: Some(1),
            pending: false,
        };
        classic.push(task);

        assert_eq!(native.len(), 1);
        assert_eq!(native[0], task);
        assert_eq!(context.vbl_tasks().len(), 1);

        let detached = native.clone();
        assert!(!detached.ptr_eq(&native));
        assert_eq!(detached.len(), 1);

        detached.clear();
        assert!(detached.is_empty());
        assert_eq!(native.len(), 1);
        assert_eq!(classic.len(), 1);
        assert_eq!(context.vbl_tasks().len(), 1);
    }

    #[test]
    fn process_apple_event_descriptors_encapsulation() {
        let descriptors = SharedProcessAppleEventDescriptors::default();
        assert!(descriptors.is_pristine());
        assert!(descriptors.events.is_empty());
        assert!(descriptors.descriptors.is_empty());
        assert!(descriptors.backing.is_empty());
        assert_eq!(descriptors.snapshot(), ProcessAppleEventDescriptors::default());

        let event = ProcessSyntheticAppleEvent {
            event_class: 0x61657674,
            event_id: 0x6F617070,
            params: HashMap::new(),
            items: Vec::new(),
        };
        let desc = ProcessAeDescriptor {
            attributes: Default::default(),
            desc_type: 0x54455854,
            data: b"hello".to_vec(),
            fields: HashMap::new(),
            items: Vec::new(),
        };

        descriptors.with_mut(|state| {
            state.events.insert(0x1000, event.clone());
            state.descriptors.insert(0x2000, desc.clone());
            state.backing.insert(0x3000, desc.clone());
        });

        assert!(!descriptors.is_pristine());
        assert_eq!(descriptors.events.len(), 1);
        assert_eq!(descriptors.descriptors.len(), 1);
        assert_eq!(descriptors.backing.len(), 1);
        assert_eq!(descriptors.events.get(&0x1000), Some(&event));
        assert_eq!(descriptors.descriptors.get(&0x2000), Some(&desc));
        assert_eq!(descriptors.backing.get(&0x3000), Some(&desc));

        let snap = descriptors.snapshot();
        assert_eq!(snap.events.len(), 1);
        assert_eq!(snap.descriptors.len(), 1);
        assert_eq!(snap.backing.len(), 1);

        descriptors.with_mut(|state| {
            state.events.clear();
            state.descriptors.clear();
            state.backing.clear();
        });
        assert!(descriptors.is_pristine());
    }

    #[test]
    fn attached_apple_event_descriptors_share_cross_isa_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic = SharedProcessAppleEventDescriptors::default();
        let mut native = SharedProcessAppleEventDescriptors::default();

        context.attach_apple_event_descriptors(&mut classic);
        context.attach_apple_event_descriptors(&mut native);

        assert!(classic.ptr_eq(&native));
        assert!(classic.ptr_eq(context.apple_event_descriptors()));

        let desc = ProcessAeDescriptor {
            attributes: Default::default(),
            desc_type: 0x54455854,
            data: b"cross-isa".to_vec(),
            fields: HashMap::new(),
            items: Vec::new(),
        };
        classic.with_mut(|state| {
            state.descriptors.insert(0x5000, desc.clone());
        });

        assert_eq!(native.descriptors.get(&0x5000), Some(&desc));
        assert_eq!(
            context.apple_event_descriptors().descriptors.get(&0x5000),
            Some(&desc)
        );

        let detached = native.clone();
        assert!(!detached.ptr_eq(&native));

        detached.with_mut(|state| {
            state.descriptors.clear();
        });
        assert!(detached.descriptors.is_empty());
        assert_eq!(native.descriptors.get(&0x5000), Some(&desc));
        assert_eq!(classic.descriptors.get(&0x5000), Some(&desc));
        assert_eq!(
            context.apple_event_descriptors().descriptors.get(&0x5000),
            Some(&desc)
        );
    }

    #[test]
    fn process_graphics_port_encapsulation() {
        let port = SharedProcessGraphicsPort::default();
        assert!(port.is_pristine());
        assert!(port.is_null());
        assert!(!port.is_valid());
        assert_eq!(port.get(), 0);
        assert_eq!(*port, 0);
        assert_eq!(port, 0);
        assert_eq!(port, &0);
        assert_eq!(0, port);
        assert_eq!(&0, port);
        assert_eq!(port.snapshot(), 0);
        assert_eq!(format!("{port}"), "0x00000000");

        let handle = port.shared_handle();
        assert!(port.ptr_eq(&handle));

        port.set(0x0012_3456);
        assert!(!port.is_pristine());
        assert!(!port.is_null());
        assert!(port.is_valid());
        assert_eq!(port.get(), 0x0012_3456);
        assert_eq!(*port, 0x0012_3456);
        assert_eq!(port, 0x0012_3456);
        assert_eq!(handle.get(), 0x0012_3456);
        assert_eq!(format!("{port}"), "0x00123456");

        let prev = port.replace(0x00AB_CDEF);
        assert_eq!(prev, 0x0012_3456);
        assert_eq!(port.get(), 0x00AB_CDEF);
        assert_eq!(port.snapshot(), 0x00AB_CDEF);

        port.clear();
        assert!(port.is_pristine());
        assert!(port.is_null());
        assert_eq!(port.get(), 0);
    }

    #[test]
    fn attached_graphics_ports_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_port = SharedProcessGraphicsPort::default();
        let mut classic_device = SharedProcessGraphicsDevice::default();
        let mut native_port = SharedProcessGraphicsPort::default();
        let mut native_device = SharedProcessGraphicsDevice::default();

        context.attach_quickdraw_selection(&mut classic_port, &mut classic_device);
        context.activate_quickdraw_selection(&mut native_port, &mut native_device);

        assert!(classic_port.ptr_eq(&native_port));
        assert!(classic_port.ptr_eq(context.current_graphics_port()));

        classic_port.set(0x0020_0000);
        assert_eq!(*native_port, 0x0020_0000);
        assert_eq!(*context.current_graphics_port(), 0x0020_0000);

        let detached = native_port.clone();
        assert!(!detached.ptr_eq(&native_port));

        detached.set(0x0030_0000);
        assert_eq!(*detached, 0x0030_0000);
        assert_eq!(*native_port, 0x0020_0000);
        assert_eq!(*classic_port, 0x0020_0000);
        assert_eq!(*context.current_graphics_port(), 0x0020_0000);
    }

    #[test]
    fn process_graphics_device_encapsulation() {
        let device = SharedProcessGraphicsDevice::default();
        assert!(device.is_pristine());
        assert!(device.is_null());
        assert!(!device.is_valid());
        assert_eq!(device.get(), 0);
        assert_eq!(*device, 0);
        assert_eq!(device, 0);
        assert_eq!(device, &0);
        assert_eq!(0, device);
        assert_eq!(&0, device);
        assert_eq!(device.snapshot(), 0);
        assert_eq!(format!("{device}"), "0x00000000");

        let handle = device.shared_handle();
        assert!(device.ptr_eq(&handle));

        device.set(0x0023_4567);
        assert!(!device.is_pristine());
        assert!(!device.is_null());
        assert!(device.is_valid());
        assert_eq!(device.get(), 0x0023_4567);
        assert_eq!(*device, 0x0023_4567);
        assert_eq!(device, 0x0023_4567);
        assert_eq!(handle.get(), 0x0023_4567);
        assert_eq!(format!("{device}"), "0x00234567");

        let prev = device.replace(0x00FE_DCBA);
        assert_eq!(prev, 0x0023_4567);
        assert_eq!(device.get(), 0x00FE_DCBA);
        assert_eq!(device.snapshot(), 0x00FE_DCBA);

        device.clear();
        assert!(device.is_pristine());
        assert!(device.is_null());
        assert_eq!(device.get(), 0);
    }

    #[test]
    fn attached_graphics_devices_share_immediately_while_clones_detach() {
        let context = ProcessContext::default();
        let mut classic_port = SharedProcessGraphicsPort::default();
        let mut classic_device = SharedProcessGraphicsDevice::default();
        let mut native_port = SharedProcessGraphicsPort::default();
        let mut native_device = SharedProcessGraphicsDevice::default();

        context.attach_quickdraw_selection(&mut classic_port, &mut classic_device);
        context.activate_quickdraw_selection(&mut native_port, &mut native_device);

        assert!(classic_device.ptr_eq(&native_device));
        assert!(classic_device.ptr_eq(context.current_graphics_device()));

        classic_device.set(0x0050_0000);
        assert_eq!(*native_device, 0x0050_0000);
        assert_eq!(*context.current_graphics_device(), 0x0050_0000);

        let detached = native_device.clone();
        assert!(!detached.ptr_eq(&native_device));

        detached.set(0x0060_0000);
        assert_eq!(*detached, 0x0060_0000);
        assert_eq!(*native_device, 0x0050_0000);
        assert_eq!(*classic_device, 0x0050_0000);
        assert_eq!(*context.current_graphics_device(), 0x0050_0000);
    }

    #[test]
    fn process_menu_tracking_encapsulation() {
        let calls = SharedGuestCallStack::default();
        let tracking = SharedProcessMenuTracking::from_inner(calls.menu_tracking_view());
        assert!(tracking.is_none());
        assert!(!tracking.is_some());
        assert!(!tracking.is_active());
        assert_eq!(tracking.snapshot(), None);
        assert_eq!(tracking.menu_handle(), None);
        assert_eq!(tracking.highlighted_item(), None);
        assert_eq!(tracking.flash_tick(), None);

        let menu = crate::menu_manager::test_process_menu_tracking(0x0012_3456);
        tracking.set(Some(menu));
        assert!(tracking.is_some());
        assert!(tracking.is_active());
        assert!(!tracking.is_none());
        assert_eq!(tracking.menu_handle(), Some(0x0012_3456));
        assert_eq!(tracking.highlighted_item(), Some(1));
        assert!(tracking.is_some_and(|s| s.menu_handle == 0x0012_3456));
        assert!(!tracking.is_some_and(|s| s.menu_handle == 0x9999));
        assert_eq!(tracking.map(|s| s.menu_handle), Some(0x0012_3456));
        assert_eq!(
            tracking
                .filter(|s| s.menu_handle == 0x0012_3456)
                .map(|s| s.menu_handle),
            Some(0x0012_3456)
        );
        assert_eq!(tracking.filter(|s| s.menu_handle == 0x9999), None);
        assert_eq!(tracking.unwrap().menu_handle, 0x0012_3456);
        assert_eq!(
            tracking.expect("active tracking").menu_handle,
            0x0012_3456
        );

        tracking.with_tracking_mut(|s| {
            s.highlighted_item = 5;
            s.set_flash_tick(99);
        });
        assert_eq!(tracking.highlighted_item(), Some(5));
        assert_eq!(tracking.flash_tick(), Some(99));

        let taken = tracking.take();
        assert_eq!(taken.map(|s| s.menu_handle), Some(0x0012_3456));
        assert!(tracking.is_none());

        let same_view = SharedProcessMenuTracking::from_inner(calls.menu_tracking_view());
        assert!(tracking.ptr_eq(&same_view));

        let cloned = tracking.clone();
        assert!(!tracking.ptr_eq(&cloned));

        let ctx = ProcessContext::default();
        assert!(ctx.menu_tracking().is_none());
        assert_eq!(ctx.menu_tracking_snapshot(), None);
        assert_eq!(ctx.with_menu_tracking_ref(|s| s.is_some()), false);
    }
}
