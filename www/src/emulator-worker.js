const PROTOCOL_VERSION = 9;
let machine = null;
let generation = 0;
let frameSequence = 0;
let booting = false;
let failed = false;
let stopping = false;
let saveFilesVersion = null;
let rendererLink = null;
let gpuCompute = null;
let m68kWasmJit = null;
let m68kJitTableOwner = null;
const m68kJitTableFreeSlots = [];

// Fallback JS trampoline used only if Rust's `__indirect_function_table` is
// unavailable; otherwise compiled 68K regions execute via Wasm `call_indirect`.
self.systemlessM68kJitRun = (handle, statePtr, ctxPtr) => {
  const fn = m68kWasmJit?.runs[handle];
  return fn ? (fn(statePtr, ctxPtr) >>> 0) : 0;
};

function releaseM68kWasmJitSlot(state, slot) {
  if (!state.table || !state.allocatedSlots.delete(slot)) return;
  state.table.set(slot, null);
  m68kJitTableFreeSlots.push(slot);
}

function allocM68kWasmJitSlot(table) {
  let slot = m68kJitTableFreeSlots.length > 0 ? m68kJitTableFreeSlots.pop() : table.grow(1);
  if (slot === 0) {
    slot = table.grow(1);
  }
  return slot;
}

function stopM68kWasmJit() {
  if (m68kWasmJit) {
    m68kWasmJit.cancelled = true;
    if (machine && !stopping) {
      try {
        machine.setM68kWasmJitEnabled?.(false);
        machine.takeM68kWasmJitRetired?.();
      } catch {
        // Machine may already be torn down on fatal error paths.
      }
    }
    if (m68kWasmJit.table) {
      for (const slot of m68kWasmJit.allocatedSlots) {
        m68kWasmJit.table.set(slot, null);
        m68kJitTableFreeSlots.push(slot);
      }
      m68kWasmJit.allocatedSlots.clear();
    }
  }
  if (m68kWasmJit) m68kWasmJit.runs = Object.create(null);
  m68kWasmJit = null;
}

function startM68kWasmJit(wasmExports, enabled) {
  stopM68kWasmJit();
  if (!machine || typeof machine.setM68kWasmJitEnabled !== "function") return;
  if (!enabled) {
    machine.setM68kWasmJitEnabled(false);
    return;
  }
  if (!wasmExports?.memory || typeof wasmExports.m68k_wasm_jit_read_u8 !== "function") return;
  const rawTable = typeof machine.m68kWasmJitFunctionTable === "function"
    ? machine.m68kWasmJitFunctionTable()
    : wasmExports.__indirect_function_table;
  let table = typeof WebAssembly !== "undefined"
    && typeof WebAssembly.Table === "function"
    && rawTable instanceof WebAssembly.Table
    && typeof rawTable.grow === "function"
    && typeof rawTable.set === "function"
    && typeof machine.setM68kWasmJitTableDispatch === "function"
    ? rawTable
    : null;
  if (table) {
    if (m68kJitTableOwner !== table) {
      m68kJitTableOwner = table;
      m68kJitTableFreeSlots.length = 0;
    }
    if (m68kJitTableFreeSlots.length === 0) {
      try {
        m68kJitTableFreeSlots.push(allocM68kWasmJitSlot(table));
      } catch {
        // Table is not growable (built without --growable-table); fall back to JS trampoline.
        table = null;
      }
    }
  }
  if (typeof machine.setM68kWasmJitTableDispatch === "function") {
    machine.setM68kWasmJitTableDispatch(table !== null);
  }
  if (!machine.setM68kWasmJitEnabled(true)) return;
  m68kWasmJit = {
    cancelled: false,
    table,
    allocatedSlots: new Set(),
    nextHandle: 1,
    runs: Object.create(null),
    imports: {
      env: {
        memory: wasmExports.memory,
        read_u8: wasmExports.m68k_wasm_jit_read_u8,
        read_u16: wasmExports.m68k_wasm_jit_read_u16,
        read_u32: wasmExports.m68k_wasm_jit_read_u32,
        write_u8: wasmExports.m68k_wasm_jit_write_u8,
        write_u16: wasmExports.m68k_wasm_jit_write_u16,
        write_u32: wasmExports.m68k_wasm_jit_write_u32,
        code_changed: wasmExports.m68k_wasm_jit_code_changed,
      },
    },
  };
}

function pumpM68kWasmJit() {
  const state = m68kWasmJit;
  if (!state || state.cancelled || !machine || stopping || failed) return;
  const retired = machine.takeM68kWasmJitRetired();
  if (retired) {
    for (let i = 0; i < retired.length; i += 1) {
      const handle = retired[i];
      if (state.table) {
        releaseM68kWasmJitSlot(state, handle);
      } else {
        delete state.runs[handle];
      }
    }
  }
  const jobs = machine.takeM68kWasmJitCompiles();
  if (!jobs || jobs.length === 0) return;
  for (const job of jobs) {
    const bytes = job.wasmBytes;
    const jobId = job.id;
    WebAssembly.compile(bytes)
      .then((module) => {
        if (state.cancelled || m68kWasmJit !== state || !machine || stopping || failed) return null;
        return WebAssembly.instantiate(module, state.imports);
      })
      .then((instance) => {
        if (!instance || state.cancelled || m68kWasmJit !== state || !machine || stopping || failed) return;
        // Link against the exact call_indirect ABI before publishing a handle.
        // A funcref table accepts any signature, and JS arity misses i64 vs i32.
        // This module imports env.run(i32, i32) -> i32 and never executes it.
        state.runValidator ??= new WebAssembly.Module(new Uint8Array([
          0, 97, 115, 109, 1, 0, 0, 0,
          1, 7, 1, 96, 2, 127, 127, 1, 127,
          2, 11, 1, 3, 101, 110, 118, 3, 114, 117, 110, 0, 0,
        ]));
        new WebAssembly.Instance(state.runValidator, { env: instance.exports });
        if (state.table) {
          const slot = allocM68kWasmJitSlot(state.table);
          let installed = false;
          try {
            state.table.set(slot, instance.exports.run);
            installed = !!machine.completeM68kWasmJitCompile(jobId, slot);
          } catch (err) {
            try { state.table.set(slot, null); } catch {}
            m68kJitTableFreeSlots.push(slot);
            throw err;
          }
          if (installed) {
            state.allocatedSlots.add(slot);
          } else {
            state.table.set(slot, null);
            m68kJitTableFreeSlots.push(slot);
          }
        } else {
          const handle = state.nextHandle++;
          if (machine.completeM68kWasmJitCompile(jobId, handle)) {
            state.runs[handle] = instance.exports.run;
          }
        }
      })
      .catch(() => {
        // Declined or failed module compilation releases the pending slot and
        // leaves execution on the portable batch executor.
        if (!state.cancelled && m68kWasmJit === state && machine && !stopping && !failed) {
          machine.cancelM68kWasmJitCompile?.(jobId);
        }
      });
  }
}

let ppcWasmJit = null;
let ppcJitTableOwner = null;
const ppcJitTableFreeSlots = [];

// Fallback JS trampoline used only if Rust's `__indirect_function_table` is
// unavailable; otherwise compiled PowerPC regions execute via Wasm `call_indirect`.
self.systemlessPpcJitRun = (handle, statePtr, ctxPtr) => {
  const fn = ppcWasmJit?.runs[handle];
  return fn ? (fn(statePtr, ctxPtr) >>> 0) : 0;
};

function releasePpcWasmJitSlot(state, slot) {
  if (!state.table || !state.allocatedSlots.delete(slot)) return;
  state.table.set(slot, null);
  ppcJitTableFreeSlots.push(slot);
}

function allocPpcWasmJitSlot(table) {
  let slot = ppcJitTableFreeSlots.length > 0 ? ppcJitTableFreeSlots.pop() : table.grow(1);
  if (slot === 0) {
    slot = table.grow(1);
  }
  return slot;
}

function stopPpcWasmJit() {
  if (ppcWasmJit) {
    ppcWasmJit.cancelled = true;
    if (machine && !stopping) {
      try {
        machine.setPpcWasmJitEnabled?.(false);
        machine.takePpcWasmJitRetired?.();
      } catch {
        // Machine may already be torn down on fatal error paths.
      }
    }
    if (ppcWasmJit.table) {
      for (const slot of ppcWasmJit.allocatedSlots) {
        ppcWasmJit.table.set(slot, null);
        ppcJitTableFreeSlots.push(slot);
      }
      ppcWasmJit.allocatedSlots.clear();
    }
  }
  if (ppcWasmJit) ppcWasmJit.runs = Object.create(null);
  ppcWasmJit = null;
}

function startPpcWasmJit(wasmExports, enabled) {
  stopPpcWasmJit();
  if (!machine || typeof machine.setPpcWasmJitEnabled !== "function") return;
  if (!enabled) {
    machine.setPpcWasmJitEnabled(false);
    return;
  }
  if (!wasmExports?.memory || typeof wasmExports.ppc_wasm_jit_lwz !== "function") return;
  const rawTable = typeof machine.ppcWasmJitFunctionTable === "function"
    ? machine.ppcWasmJitFunctionTable()
    : wasmExports.__indirect_function_table;
  let table = typeof WebAssembly !== "undefined"
    && typeof WebAssembly.Table === "function"
    && rawTable instanceof WebAssembly.Table
    && typeof rawTable.grow === "function"
    && typeof rawTable.set === "function"
    && typeof machine.setPpcWasmJitTableDispatch === "function"
    ? rawTable
    : null;
  if (table) {
    if (ppcJitTableOwner !== table) {
      ppcJitTableOwner = table;
      ppcJitTableFreeSlots.length = 0;
    }
    if (ppcJitTableFreeSlots.length === 0) {
      try {
        ppcJitTableFreeSlots.push(allocPpcWasmJitSlot(table));
      } catch {
        // Table is not growable (built without --growable-table); fall back to JS trampoline.
        table = null;
      }
    }
  }
  if (typeof machine.setPpcWasmJitTableDispatch === "function") {
    machine.setPpcWasmJitTableDispatch(table !== null);
  }
  if (!machine.setPpcWasmJitEnabled(true)) return;
  ppcWasmJit = {
    cancelled: false,
    table,
    allocatedSlots: new Set(),
    nextHandle: 1,
    runs: Object.create(null),
    imports: {
      env: {
        memory: wasmExports.memory,
        lbz: wasmExports.ppc_wasm_jit_lbz,
        lhz: wasmExports.ppc_wasm_jit_lhz,
        lha: wasmExports.ppc_wasm_jit_lha,
        lwz: wasmExports.ppc_wasm_jit_lwz,
        stb: wasmExports.ppc_wasm_jit_stb,
        sth: wasmExports.ppc_wasm_jit_sth,
        stw: wasmExports.ppc_wasm_jit_stw,
        step: wasmExports.ppc_wasm_jit_step,
        code_changed: wasmExports.ppc_wasm_jit_code_changed,
      },
    },
  };
}

function pumpPpcWasmJit() {
  const state = ppcWasmJit;
  if (!state || state.cancelled || !machine || stopping || failed) return;
  const retired = machine.takePpcWasmJitRetired();
  if (retired) {
    for (let i = 0; i < retired.length; i += 1) {
      const handle = retired[i];
      if (state.table) {
        releasePpcWasmJitSlot(state, handle);
      } else {
        delete state.runs[handle];
      }
    }
  }
  const jobs = machine.takePpcWasmJitCompiles();
  if (!jobs || jobs.length === 0) return;
  for (const job of jobs) {
    const bytes = job.wasmBytes;
    const jobId = job.id;
    WebAssembly.compile(bytes)
      .then((module) => {
        if (state.cancelled || ppcWasmJit !== state || !machine || stopping || failed) return null;
        return WebAssembly.instantiate(module, state.imports);
      })
      .then((instance) => {
        if (!instance || state.cancelled || ppcWasmJit !== state || !machine || stopping || failed) return;
        // Link against the exact call_indirect ABI before publishing a handle.
        // A funcref table accepts any signature, and JS arity misses i64 vs i32.
        // This module imports env.run(i32, i32) -> i32 and never executes it.
        state.runValidator ??= new WebAssembly.Module(new Uint8Array([
          0, 97, 115, 109, 1, 0, 0, 0,
          1, 7, 1, 96, 2, 127, 127, 1, 127,
          2, 11, 1, 3, 101, 110, 118, 3, 114, 117, 110, 0, 0,
        ]));
        new WebAssembly.Instance(state.runValidator, { env: instance.exports });
        if (state.table) {
          const slot = allocPpcWasmJitSlot(state.table);
          let installed = false;
          try {
            state.table.set(slot, instance.exports.run);
            installed = !!machine.completePpcWasmJitCompile(jobId, slot);
          } catch (err) {
            try { state.table.set(slot, null); } catch {}
            ppcJitTableFreeSlots.push(slot);
            throw err;
          }
          if (installed) {
            state.allocatedSlots.add(slot);
          } else {
            state.table.set(slot, null);
            ppcJitTableFreeSlots.push(slot);
          }
        } else {
          const handle = state.nextHandle++;
          if (machine.completePpcWasmJitCompile(jobId, handle)) {
            state.runs[handle] = instance.exports.run;
          }
        }
      })
      .catch(() => {
        // Declined or failed module compilation releases the pending slot and
        // leaves execution on the interpreter.
        if (!state.cancelled && ppcWasmJit === state && machine && !stopping && !failed) {
          machine.cancelPpcWasmJitCompile?.(jobId);
        }
      });
  }
}

// Guest-visible QuickDraw/QD3D compute runs in a dedicated WebGPU worker. The
// wasm proxy calls this global and blocks until the reply is published.
self.systemlessGpuCompute = (request, capacity) => {
  if (!gpuCompute?.link) throw new Error("GPU compute is not connected");
  return gpuCompute.link.call(request, capacity);
};

function stopGpuCompute() {
  const state = gpuCompute;
  gpuCompute = null;
  if (!state) return;
  state.cancelled = true;
  state.worker?.terminate();
  state.link?.fail("GPU compute stopped");
}

// Enable dispatch only once both the machine and the device are ready.
function applyGpuCompute() {
  const state = gpuCompute;
  if (!state?.link?.ready || !machine || state.applied) return;
  state.applied = true;
  if (typeof machine.setGpuCompute !== "function" || !machine.setGpuCompute(state.mode)) {
    state.link.fail("Runtime does not support GPU compute");
    return;
  }
  reply({ type: "gpuCompute", state: "ready", mode: state.mode, adapter: state.adapter });
}

async function startGpuCompute(message) {
  const options = message.gpuCompute;
  if (!options || options.mode === "off") return;
  const state = gpuCompute = { mode: options.mode, cancelled: false, applied: false, worker: null, link: null, adapter: null };
  const unavailable = reason => {
    if (gpuCompute !== state) return;
    reply({ type: "gpuCompute", state: "unavailable", mode: state.mode, message: String(reason) });
    stopGpuCompute();
  };
  try {
    const search = new URL(self.location.href).search;
    const bridgeUrl = new URL("./gpu-compute-bridge.js", self.location.href);
    bridgeUrl.search = search;
    const bridge = await import(bridgeUrl.href);
    if (state.cancelled) return;
    const reason = bridge.availability(self);
    if (reason) { unavailable(reason); return; }
    const workerUrl = new URL("./gpu-compute-worker.js", self.location.href);
    workerUrl.search = search;
    const channel = new MessageChannel();
    const control = new SharedArrayBuffer(bridge.CONTROL_BYTES);
    state.link = new bridge.GpuComputeLink({
      port: channel.port1, control, timeoutMs: options.timeoutMs,
      onFailure: failure => {
        if (gpuCompute !== state) return;
        state.worker?.terminate();
        state.worker = null;
        reply({ type: "gpuCompute", state: "failed", mode: state.mode, message: failure });
      },
    });
    channel.port1.onmessage = ({ data }) => {
      if (data?.type === "ready") {
        state.adapter = data.adapter;
        state.link.ready = true;
        applyGpuCompute();
      } else if (data?.type === "unavailable") {
        unavailable(data.message);
      }
    };
    state.worker = new Worker(workerUrl.href);
    state.worker.onerror = event => { event.preventDefault?.(); unavailable(event.message || "GPU compute worker failed"); };
    state.worker.postMessage({ type: "init", protocol: bridge.GPU_COMPUTE_PROTOCOL, port: channel.port2, control,
      bridgeUrl: bridgeUrl.href, moduleUrl: message.moduleUrl, wasmUrl: message.wasmUrl,
      injectFailureAfterMs: options.injectFailureAfterMs }, [channel.port2]);
  } catch (error) {
    unavailable(error?.message || error);
  }
}

function disconnectRenderer() {
  const link = rendererLink;
  rendererLink = null;
  if (link) {
    link.cancelled = true;
    link.presenter?.dispose();
    link.port.close();
  }
}

async function connectRenderer(message) {
  disconnectRenderer();
  const link = rendererLink = { id: message.rendererGeneration, port: message.port, cancelled: false, presenter: null };
  try {
    if (message.rendererProtocol !== 5) throw new Error("Direct renderer protocol mismatch");
    const url = new URL("./renderer-owner.js", self.location.href);
    url.search = new URL(self.location.href).search;
    const bindings = await import(url.href);
    if (link.cancelled || stopping || failed) return;
    if (bindings.DIRECT_RENDERER_PROTOCOL !== 2) throw new Error("Direct transport assets mismatch");
    link.presenter = new bindings.RendererOwner(link.port,
      { generation, rendererGeneration: link.id },
      { sequence: message.sequence, displayGeneration: message.displayGeneration, notify: reply });
  } catch (error) {
    if (link.cancelled) return;
    reply({ type: "rendererStatus", rendererGeneration: link.id, event: "error", message: String(error?.message || error) });
    disconnectRenderer();
  }
}

function publishSaveFiles(type = "saveFiles", requestId) {
  const version = machine.saveFilesVersion();
  if (type === "saveFiles" && requestId === undefined && version === saveFilesVersion) return;
  const files = machine.saveFiles();
  saveFilesVersion = version;
  reply({ type, files, saveFilesVersion: version, requestId }, files.map(file => file.macbinary.buffer));
}

function reply(message, transfer = []) {
  self.postMessage({ ...message, generation, protocolVersion: PROTOCOL_VERSION }, transfer);
}

// Keep brief input down for six Macintosh ticks (100 ms of guest time).
// Host time can run ahead while a slow game draws before polling input.
const MIN_PRESS_TICKS = 6;
let guestTick = 0;
let uiTracking = false;
const pressed = new Map();
const pendingReleases = new Map();

function press(id, apply) {
  pendingReleases.get(id)?.();
  pendingReleases.delete(id);
  apply();
  if (!pressed.has(id)) pressed.set(id, { at: guestTick, ranGuest: false });
}

// Tracking loops consume input while guest time is frozen. Waiting for the
// minimum tick duration there would prevent MenuSelect from ever seeing up.
function canRelease(state) {
  return state.ranGuest && (uiTracking || ((guestTick - state.at) >>> 0) >= MIN_PRESS_TICKS);
}

function release(id, apply) {
  const state = pressed.get(id);
  const finish = () => { apply(); pressed.delete(id); };
  if (state && !canRelease(state)) {
    pendingReleases.set(id, finish);
  } else {
    pendingReleases.delete(id);
    finish();
  }
}

self.onmessage = async (event) => {
  const message = event.data || {};
  try {
    if (message.type === "boot") {
      if (booting || machine || stopping || failed) throw new Error("Runtime worker is already started");
      generation = message.generation;
      if (message.protocolVersion !== PROTOCOL_VERSION) {
        throw new Error("Runtime worker assets use an incompatible protocol");
      }
      booting = true;
      startGpuCompute(message);
      reply({ type: "progress", progress: JSON.stringify("LoadingExecutable") });
      const bindings = await import(message.moduleUrl);
      const wasmExports = await bindings.default(message.wasmUrl);
      if (typeof bindings.WorkerMachine.runtimeProtocolVersion !== "function"
          || bindings.WorkerMachine.runtimeProtocolVersion() !== PROTOCOL_VERSION) {
        throw new Error("Runtime Wasm assets use an incompatible protocol");
      }
      machine = await bindings.WorkerMachine.create(
        new Uint8Array(message.gameBytes),
        message.config,
        message.pluginForks || [],
        (progress) => reply({ type: "progress", progress }),
      );
      booting = false;
      applyGpuCompute();
      startM68kWasmJit(wasmExports, !!message.m68kWasmJit);
      startPpcWasmJit(wasmExports, !!message.ppcWasmJit);
      publishSaveFiles("ready");
      return;
    }
    if (message.generation !== generation || !machine || failed || stopping) return;
    if (message.type === "connectRenderer") { await connectRenderer(message); return; }
    if (message.type === "disconnectRenderer") {
      if (rendererLink?.id === message.rendererGeneration) disconnectRenderer();
      return;
    }
    if (message.type === "shutdown") {
      disconnectRenderer();
      stopGpuCompute();
      stopM68kWasmJit();
      stopPpcWasmJit();
      stopping = true;
      await machine.flushSaves();
      machine.free();
      machine = null;
      reply({ type: "stopped" });
      return;
    }

    if (message.type === "frame") {
      const result = machine.runFrame(message.queuedAudioSamples ?? -1, !!message.debug, message.outputScale ?? 1, !!message.forceRender, !!message.indexedRender, !!message.compactRender, !!message.measurePresentation, message.cursorScale ?? 0);
      guestTick = result.guestTick >>> 0;
      uiTracking = !!result.uiTracking;
      if (result.lastSteps > 0 || !result.running) {
        for (const state of pressed.values()) state.ranGuest = true;
      }
      for (const [id, apply] of pendingReleases) {
        const state = pressed.get(id);
        if (!result.running || canRelease(state)) {
          apply();
          pendingReleases.delete(id);
        }
      }
      if (message.directRender && rendererLink?.presenter) {
        try { rendererLink.presenter.submit(result); }
        catch (error) { rendererLink.presenter.fail(error); }
      }
      const transfer = [];
      if (result.frame) transfer.push(result.frame.buffer);
      if (result.audio) transfer.push(result.audio.buffer);
      if (result.compactFrame) transfer.push(result.compactFrame.compact.cells.buffer, result.compactFrame.compact.detail.buffer);
      if (result.indexedFrame) {
        transfer.push(result.indexedFrame.pixels.buffer, result.indexedFrame.palette.buffer);
        if (result.indexedFrame.cursor) transfer.push(result.indexedFrame.cursor.pixels.buffer);
      }
      if (result.gpuFrame) {
        for (const texture of result.gpuFrame.textures) transfer.push(texture.rgba.buffer);
        for (const draw of result.gpuFrame.draws) transfer.push(draw.vertices.buffer);
      }
      if (gpuCompute?.link) result.gpuComputeTiming = gpuCompute.link.timing();
      pumpM68kWasmJit();
      pumpPpcWasmJit();
      const discs = machine.takeDiscChanges();
      if (discs !== undefined) reply({ type: "discs", discs });
      publishSaveFiles();
      reply({ type: "frame", ...result, sequence: ++frameSequence }, transfer);
      return;
    }
    if (message.type === "enableGpu") machine.setGpuRendererEnabled(!!message.enabled);
    if (message.type === "mouseDown") press("mouse", () => machine.mouseDown(message.v, message.h));
    else if (message.type === "mouseUp") release("mouse", () => machine.mouseUp(message.v, message.h));
    else if (message.type === "mouseMove") machine.mouseMove(message.v, message.h);
    else if (message.type === "keyDown") press(message.macKey, () => machine.keyDown(message.macKey, message.charCode));
    else if (message.type === "keyUp") release(message.macKey, () => machine.keyUp(message.macKey, message.charCode));
    else if (message.type === "insertDisc" || message.type === "removeDisc") {
      if (message.type === "insertDisc") machine.insertDisc(new Uint8Array(message.bytes));
      else machine.removeDisc(message.reference);
      reply({ type: "discs", discs: machine.takeDiscChanges(), completed: true });
    } else if (message.type === "importSave") {
      machine.importSave(new Uint8Array(message.bytes));
      publishSaveFiles("saveFiles", message.requestId);
    } else if (message.type === "deleteSave") {
      machine.deleteSave(message.path);
      publishSaveFiles("saveFiles", message.requestId);
    }
  } catch (error) {
    // A rejected image or busy drive is recoverable. A Wasm trap may have
    // interrupted a mutation before Rust could restore the machine state.
    const discCommand = message.type === "insertDisc" || message.type === "removeDisc";
    const fatal = discCommand
      ? error instanceof WebAssembly.RuntimeError
      : !["importSave", "deleteSave"].includes(message.type);
    failed ||= fatal;
    if (fatal) { disconnectRenderer(); stopGpuCompute(); stopM68kWasmJit(); stopPpcWasmJit(); }
    reply({
      type: "error",
      fatal,
      operation: message.type,
      requestId: message.requestId,
      message: error instanceof Error ? error.message : String(error),
    });
  } finally {
    if (message.type !== "boot" && message.generation === generation &&
        Number.isSafeInteger(message.commandSequence)) {
      reply({ type: "commandAck", commandSequence: message.commandSequence });
    }
  }
};
