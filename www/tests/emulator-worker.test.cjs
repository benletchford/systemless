const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');

function worker(steps = () => 1, frameTicks = 6, cloneTransfers = false, options = {}) {
  const keys = new Set();
  const frames = [];
  const messages = [];
  let mouse = false;
  let releasedAt;
  let now = 0;
  let guestTick = 0;
  let running = true;
  let uiTracking = false;
  const stub = {
    takeDiscChanges: () => undefined,
    saveFilesVersion: () => "0",
    saveFiles: () => [],
    keyDown: key => keys.add(key),
    keyUp: key => keys.delete(key),
    mouseDown: () => { mouse = true; },
    mouseUp: (v, h) => { mouse = false; releasedAt = [v, h]; },
    runFrame: () => {
      frames.push({ keys: [...keys], mouse });
      now += 90;
      guestTick = (guestTick + frameTicks) >>> 0;
      return { lastSteps: steps(), guestTick, running, uiTracking };
    },
  };
  const context = vm.createContext({
    URL, loadRenderer: options.loadRenderer, loadBridge: options.loadBridge, ...options.globals,
    self: { location: {href:"https://example.test/emulator-worker.js?runtime=test"}, postMessage(message, transfer = []) { messages.push(cloneTransfers ? structuredClone(message, { transfer }) : message); }, ...options.self },
    stub,
    performance: { now: () => now },
  });
  vm.runInContext(fs.readFileSync(path.join(__dirname, '../src/emulator-worker.js'), 'utf8')
    .replace('await import(url.href)', 'await loadRenderer(url.href)')
    .replace('await import(bridgeUrl.href)', 'await loadBridge(bridgeUrl.href)'), context);
  vm.runInContext('machine = stub; saveFilesVersion = stub.saveFilesVersion()', context);
  return {
    context,
    send: (type, fields = {}) => context.self.onmessage({ data: { type, generation: 0, ...fields } }),
    frames,
    messages,
    override: fields => Object.assign(stub, fields),
    advance: ms => { now += ms; },
    setTick: tick => { guestTick = tick; },
    halt: () => { running = false; },
    trackUi: () => { uiTracking = true; },
    releasedAt: () => releasedAt,
  };
}

test('a brief key press is visible to one frame, then released', async () => {
  const w = worker();
  await w.send('keyDown', { macKey: 37, charCode: 108 });
  await w.send('keyUp', { macKey: 37, charCode: 108 });
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], []]);
});

test('held keys persist and release without an extra frame of delay', async () => {
  const w = worker();
  await w.send('keyDown', { macKey: 126 });
  await w.send('frame');
  await w.send('frame');
  await w.send('keyUp', { macKey: 126 });
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[126], [126], []]);
});

test('a presentation-only frame cannot consume the pending press', async () => {
  let steps = 0;
  const w = worker(() => steps);
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  await w.send('frame');
  steps = 1;
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], [37], []]);
});

test('brief input lasts through several short CPU slices', async () => {
  const w = worker(() => 1, 2);
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  for (let i = 0; i < 4; i++) await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], [37], [37], []]);
});

test('keyboard repeat does not extend the minimum release time', async () => {
  const w = worker();
  await w.send('keyDown', { macKey: 37 });
  await w.send('frame');
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], []]);
});

test('a duplicate release cannot expire the press using host time', async () => {
  const w = worker(() => 1, 2);
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  await w.send('frame');
  w.advance(10_000);
  await w.send('keyUp', { macKey: 37 });
  await w.send('frame');
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], [37], [37], []]);
});

test('a brief click is visible to one frame and retains release coordinates', async () => {
  const w = worker();
  await w.send('mouseDown', { v: 10, h: 20 });
  await w.send('mouseUp', { v: 11, h: 21 });
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.mouse), [true, false]);
  assert.deepEqual(w.releasedAt(), [11, 21]);
});

test('a new press is not cancelled by a previous pending release', async () => {
  const w = worker();
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  await w.send('keyDown', { macKey: 37 });
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], [37]]);
});

test('host time does not release a key while guest ticks are stalled', async () => {
  const w = worker(() => 1, 0);
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  w.advance(10_000);
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[37], [37]]);
  w.halt();
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.at(-1).keys, []);
});

test('minimum press survives guest tick wraparound', async () => {
  const w = worker(() => 1, 2);
  w.setTick(0xfffffffa);
  await w.send('frame');
  await w.send('keyDown', { macKey: 37 });
  await w.send('keyUp', { macKey: 37 });
  for (let i = 0; i < 4; i++) await w.send('frame');
  assert.deepEqual(w.frames.slice(1).map(f => f.keys), [[37], [37], [37], []]);
});


test('a pending mouse release reaches menu tracking with frozen guest ticks', async () => {
  const w = worker(() => 1, 0);
  await w.send('mouseDown', { v: 10, h: 120 });
  await w.send('mouseUp', { v: 50, h: 120 });
  w.trackUi();
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.mouse), [true, false]);
  assert.deepEqual(w.releasedAt(), [50, 120]);
});

test('release after entering tracking does not wait for another guest tick', async () => {
  const w = worker(() => 1, 0);
  await w.send('mouseDown', { v: 10, h: 120 });
  w.trackUi();
  await w.send('frame');
  await w.send('mouseUp', { v: 50, h: 120 });
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.mouse), [true, false]);
});

test('tracking still gives new input a guest slice before releasing it', async () => {
  let steps = 0;
  const w = worker(() => steps, 0);
  w.trackUi();
  await w.send('frame');
  await w.send('keyDown', { macKey: 53 });
  await w.send('keyUp', { macKey: 53 });
  await w.send('frame');
  steps = 1;
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[], [53], [53], []]);
});


test('stale generation commands cannot affect the current runtime', async () => {
  const w = worker();
  await w.send('keyDown', { generation: 99, macKey: 37 });
  await w.send('frame', { generation: 99 });
  await w.send('frame');
  assert.deepEqual(w.frames.map(f => f.keys), [[]]);
  assert.equal(w.messages.length, 1);
  assert.equal(w.messages[0].generation, 0);
});

test('completed frames have monotonic sequence IDs even with frozen guest ticks', async () => {
  const w = worker(() => 1, 0);
  await w.send('frame');
  await w.send('frame');
  assert.deepEqual(w.messages.map(m => m.sequence), [1, 2]);
  assert.deepEqual(w.messages.map(m => m.guestTick), [0, 0]);
});

test('a failed runtime frame stops execution without retrying guest work', async () => {
  const w = worker(() => { throw new Error('guest failure'); });
  await w.send('frame');
  await w.send('frame');
  assert.equal(w.frames.length, 1);
  assert.equal(w.messages[0].type, 'error');
  assert.equal(w.messages[0].fatal, true);
  assert.match(w.messages[0].message, /guest failure/);
});

test('a save command failure remains visible without stopping gameplay', async () => {
  const w = worker();
  w.override({ importSave() { throw new Error('invalid save'); } });
  await w.send('importSave', { bytes: new Uint8Array() });
  await w.send('frame');
  assert.equal(w.messages[0].fatal, false);
  assert.equal(w.messages[0].operation, 'importSave');
  assert.equal(w.messages[1].type, 'frame');
});

test('normal gameplay publishes saves only when the version changes', async () => {
  const w = worker();
  let version = "0";
  let exports = 0;
  w.override({ saveFilesVersion: () => version, saveFiles: () => { exports++; return []; } });
  await w.send('frame');
  version = "1";
  await w.send('frame');
  await w.send('frame');
  version = "2";
  await w.send('frame');
  assert.equal(exports, 2);
  assert.deepEqual(w.messages.filter(m => m.type === 'saveFiles').map(m => m.saveFilesVersion), ['1', '2']);
});

test('save commands acknowledge even an unchanged list and recover after errors', async () => {
  const w = worker();
  w.override({ deleteSave() {}, importSave() { throw new Error('invalid import'); } });
  await w.send('deleteSave', { path: 'Pilots/Test', requestId: 1 });
  await w.send('importSave', { bytes: new Uint8Array(), requestId: 2 });
  await w.send('deleteSave', { path: 'Pilots/Test', requestId: 3 });
  assert.deepEqual(w.messages.map(m => [m.type, m.requestId]), [['saveFiles', 1], ['error', 2], ['saveFiles', 3]]);
  assert.equal(w.messages[1].fatal, false);
});

test('commands acknowledge after application, including recoverable save errors', async () => {
  const w = worker();
  await w.send('keyDown', { macKey: 37, commandSequence: 1 });
  await w.send('frame', { commandSequence: 2 });
  await w.send('importSave', { bytes: new Uint8Array(), requestId: 1, commandSequence: 3 });
  assert.deepEqual(w.messages.map(m => [m.type, m.commandSequence]), [
    ['commandAck', 1], ['frame', undefined], ['commandAck', 2],
    ['error', undefined], ['commandAck', 3],
  ]);
  assert.deepEqual(w.frames[0].keys, [37]);
});

test('shutdown finishes saves before releasing the owning machine', async () => {
  const w = worker();
  let commit;
  let freed = false;
  w.override({ flushSaves: () => new Promise(resolve => { commit = resolve; }), free: () => { freed = true; } });
  const shutdown = w.send('shutdown', { commandSequence: 1 });
  await w.send('frame');
  assert.equal(w.frames.length, 0);
  assert.equal(freed, false);
  assert.equal(w.messages.length, 0);
  commit();
  await shutdown;
  assert.equal(freed, true);
  assert.deepEqual(w.messages.map(m => m.type), ['stopped', 'commandAck']);
});

test('shutdown reports a save failure without claiming a completed flush', async () => {
  const w = worker();
  w.override({ flushSaves: async () => { throw new Error('write aborted'); } });
  await w.send('shutdown');
  assert.equal(w.messages[0].type, 'error');
  assert.match(w.messages[0].message, /write aborted/);
  assert.equal(w.messages.some(m => m.type === 'stopped'), false);
});


test('presenter recovery requests a fresh image without recreating the guest', async () => {
  const w = worker();
  const calls = [];
  w.override({ runFrame: (...args) => { calls.push(args); return { running: false, guestTick: 100, lastSteps: 0 }; } });
  await w.send('frame', { forceRender: true, outputScale: 2 });
  assert.deepEqual(calls, [[-1, false, 2, true, false, false, false, 0]]);
  assert.equal(w.messages.filter(message => message.type === 'frame').length, 1);
});


test('indexed owner packets transfer indices, palette and cursor together', async () => {
  const w = worker(() => 1, 6, true);
  const packet = { pixels: new Uint8Array(6), palette: new Uint8Array(1024), cursor: { pixels: new Uint8Array(4) } };
  const calls = [];
  w.override({ runFrame: (...args) => { calls.push(args); return { running: true, guestTick: 100, lastSteps: 0, indexedFrame: packet }; } });
  await w.send('frame', { indexedRender: true, cursorScale: 1.5 });
  assert.deepEqual(calls, [[-1, false, 1, false, true, false, false, 1.5]]);
  assert.equal(w.messages.find(message => message.type === 'frame').indexedFrame.palette.byteLength, 1024);
  assert.equal(packet.pixels.byteLength, 0); assert.equal(packet.palette.byteLength, 0);
  assert.equal(packet.cursor.pixels.byteLength, 0);
});


test('compact owner snapshots transfer cells and empty detail without guest restart', async () => {
  const w = worker(() => 1, 6, true);
  const compact = { cells:new Uint32Array([0x123456]), detail:new Uint32Array(0) };
  const calls = [];
  w.override({ runFrame:(...args)=>{calls.push(args);return {running:true,guestTick:100,lastSteps:0,compactFrame:{compact}};} });
  await w.send('frame',{compactRender:true,measurePresentation:true});
  assert.deepEqual(calls,[[-1,false,1,false,false,true,true,0]]);
  assert.equal(compact.cells.byteLength,0);
  assert.equal(w.messages.find(message=>message.type==='frame').compactFrame.compact.cells[0],0x123456);
});


test('cancelled renderer import never attaches a stale port or stops the owner', async () => {
  let resolve, constructed=0;
  const load = new Promise(done=>{resolve=done;});
  const w=worker(()=>1,6,false,{loadRenderer:()=>load});
  const port={close(){this.closed=true;}};
  const connecting=w.send('connectRenderer',{rendererGeneration:2,rendererProtocol:5,port});
  await w.send('frame');
  await w.send('disconnectRenderer',{rendererGeneration:2});
  resolve({DIRECT_RENDERER_PROTOCOL:2,RendererOwner:class {constructor(){constructed++;}}});
  await connecting;
  await w.send('frame');
  assert.equal(port.closed,true);assert.equal(constructed,0);assert.equal(w.frames.length,2);
  assert.equal(w.messages.some(m=>m.type==='error'),false);
});

test('renderer module failure remains a presenter error while guest execution continues', async () => {
  const w=worker(()=>1,6,false,{loadRenderer:async()=>{throw new Error('module unavailable');}});
  const port={close(){this.closed=true;}};
  await w.send('connectRenderer',{rendererGeneration:2,rendererProtocol:5,port});
  await w.send('frame');
  assert.equal(port.closed,true);assert.equal(w.frames.length,1);
  assert.equal(w.messages.find(m=>m.type==='rendererStatus').event,'error');
  assert.equal(w.messages.some(m=>m.type==='error'),false);
});

function computeWorker(options = {}) {
  const workers = [];
  class FakeWorker {
    constructor(url) { this.url = url; this.posted = []; this.terminated = false; workers.push(this); }
    postMessage(message, transfer) { this.posted.push({ message, transfer }); }
    terminate() { this.terminated = true; }
  }
  const bridgeUrl = require('node:url').pathToFileURL(path.join(__dirname, '../src/gpu-compute-bridge.js')).href;
  const w = worker(() => 1, 6, false, {
    loadBridge: url => { w.bridgeImports.push(url); return import(bridgeUrl); },
    globals: { Worker: FakeWorker, MessageChannel, SharedArrayBuffer, Int32Array, Uint8Array, Atomics },
    self: { crossOriginIsolated: options.isolated ?? true, navigator: { gpu: {} } },
  });
  w.bridgeImports = [];
  w.workers = workers;
  w.start = mode => vm.runInContext(
    `startGpuCompute(${JSON.stringify({ gpuCompute: { mode, timeoutMs: 250 }, moduleUrl: '/m.js', wasmUrl: '/m.wasm' })})`, w.context);
  w.computeReady = async () => {
    const port = workers[0].posted[0].message.port;
    port.postMessage({ type: 'ready', adapter: 'Test GPU (BrowserWebGpu)' });
    // Port delivery is asynchronous; wait for the worker's status reply.
    const deadline = Date.now() + 5000;
    while (!w.messages.some(m => m.type === 'gpuCompute') && Date.now() < deadline) {
      await new Promise(resolve => setTimeout(resolve, 5));
    }
    port.close();
  };
  return w;
}

test('GPU compute stays off without cross-origin isolation', async () => {
  const w = computeWorker({ isolated: false });
  await w.start('adaptive');
  assert.equal(w.workers.length, 0);
  assert.deepEqual(w.messages.map(m => [m.type, m.state, m.message]),
    [['gpuCompute', 'unavailable', 'page is not cross-origin isolated']]);
  assert.throws(() => w.context.self.systemlessGpuCompute(new Uint8Array(1), 16), /not connected/);
});

test('GPU compute enables guest dispatch only after the device is ready', async () => {
  const w = computeWorker();
  const modes = [];
  w.override({ setGpuCompute: mode => { modes.push(mode); return true; }, flushSaves: async () => {}, free() {} });
  await w.start('force');
  assert.equal(w.workers.length, 1);
  assert.match(w.workers[0].url, /\/gpu-compute-worker\.js\?runtime=test$/);
  const init = w.workers[0].posted[0].message;
  assert.equal(init.type, 'init');
  assert.equal(init.protocol, 1);
  assert.ok(init.control instanceof SharedArrayBuffer);
  assert.deepEqual([init.moduleUrl, init.wasmUrl], ['/m.js', '/m.wasm']);
  assert.deepEqual(modes, [], 'no guest work is routed before the device exists');
  await w.computeReady();
  assert.deepEqual(modes, ['force']);
  assert.deepEqual(w.messages.map(m => [m.type, m.state, m.adapter]),
    [['gpuCompute', 'ready', 'Test GPU (BrowserWebGpu)']]);
  await w.send('shutdown');
  assert.equal(w.workers[0].terminated, true);
  assert.throws(() => w.context.self.systemlessGpuCompute(new Uint8Array(1), 16), /not connected/);
});

test('a runtime without GPU compute support releases the compute worker', async () => {
  const w = computeWorker();
  await w.start('adaptive');
  await w.computeReady();
  assert.equal(w.workers[0].terminated, true);
  assert.deepEqual(w.messages.map(m => [m.type, m.state, m.message]),
    [['gpuCompute', 'failed', 'Runtime does not support GPU compute']]);
});

function fakeM68kJitExports() {
  const noop = () => 0n;
  return {
    memory: new WebAssembly.Memory({ initial: 1 }),
    m68k_wasm_jit_read_u8: noop,
    m68k_wasm_jit_read_u16: noop,
    m68k_wasm_jit_read_u32: noop,
    m68k_wasm_jit_write_u8: noop,
    m68k_wasm_jit_write_u16: noop,
    m68k_wasm_jit_write_u32: noop,
    m68k_wasm_jit_code_changed: () => 0,
  };
}

// Minimal valid WebAssembly module exporting `run(i32, i32) -> i32` returning 42.
const MINIMAL_RUN_42_WASM = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x07, 0x01, 0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f,
  0x03, 0x02, 0x01, 0x00,
  0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00,
  0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b,
]);

test('m68k wasm JIT compiles queued regions asynchronously and dispatches installed handles', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  const installed = [];
  let queued = [{ id: 7, wasmBytes: MINIMAL_RUN_42_WASM }];
  let retired = [];
  let enabled = false;
  w.override({
    setM68kWasmJitEnabled: v => { enabled = v; return true; },
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => { const out = retired; retired = []; return out; },
    completeM68kWasmJitCompile: (id, handle) => { installed.push([id, handle]); return true; },
    cancelM68kWasmJitCompile: () => true,
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  assert.equal(enabled, true);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (installed.length === 0 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(installed, [[7, 1]]);
  assert.equal(w.context.self.systemlessM68kJitRun(1, 0, 0), 42);

  // Retiring the handle on the next frame releases its dispatch slot.
  retired = [1];
  queued = [{ id: 8, wasmBytes: MINIMAL_RUN_42_WASM }];
  await w.send('frame');
  assert.equal(w.context.self.systemlessM68kJitRun(1, 0, 0), 0);
  const retryDeadline = Date.now() + 2000;
  while (installed.length < 2 && Date.now() < retryDeadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(installed, [[7, 1], [8, 2]]);
  assert.equal(vm.runInContext('Object.keys(m68kWasmJit.runs).filter(key => key !== \'0\').length', w.context), 1);
});

test('m68k wasm JIT discards stale compile results without installing dispatch handles', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  let queued = [{ id: 9, wasmBytes: MINIMAL_RUN_42_WASM }];
  let completed = 0;
  w.override({
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: () => { completed += 1; return false; },
    cancelM68kWasmJitCompile: () => true,
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (completed === 0 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(completed, 1);
  assert.equal(w.context.self.systemlessM68kJitRun(1, 0, 0), 0);
});

test('m68k wasm JIT cancels a valid module without a run export before installation', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  // An empty module compiles and instantiates successfully.
  const empty = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
  let queued = [{ id: 17, wasmBytes: empty }];
  const calls = [];
  w.override({
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => queued.splice(0),
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: id => { calls.push(['complete', id]); return true; },
    cancelM68kWasmJitCompile: id => { calls.push(['cancel', id]); return true; },
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (!calls.length && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(calls, [['cancel', 17]]);
});

test('m68k wasm JIT cancels a valid module with an incompatible run signature before installation', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  // Same arity, but the first pointer is i64 instead of i32.
  const wrongType = MINIMAL_RUN_42_WASM.slice();
  wrongType[13] = 0x7e;
  assert.equal(WebAssembly.validate(wrongType), true);
  let queued = [{ id: 17, wasmBytes: wrongType }];
  const calls = [];
  w.override({
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => queued.splice(0),
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: id => { calls.push(['complete', id]); return true; },
    cancelM68kWasmJitCompile: id => { calls.push(['cancel', id]); return true; },
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (!calls.length && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(calls, [['cancel', 17]]);
});

test('m68k wasm JIT cancels pending job when module compilation fails', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  let queued = [{ id: 13, wasmBytes: new Uint8Array([0xde, 0xad, 0xbe, 0xef]) }];
  const cancelled = [];
  w.override({
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: () => { throw new Error('must not complete failed compile'); },
    cancelM68kWasmJitCompile: id => { cancelled.push(id); return true; },
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (cancelled.length === 0 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(cancelled, [13]);
});

test('m68k wasm JIT cancels pending compiles and clears handles on shutdown', async () => {
  let resolveCompile;
  const fakeWasm = {
    compile: () => new Promise(resolve => { resolveCompile = resolve; }),
    instantiate: async () => ({ exports: { run: () => 99 } }),
  };
  const w = worker(() => 1, 6, false, { globals: { WebAssembly: fakeWasm } });
  let queued = [{ id: 11, wasmBytes: MINIMAL_RUN_42_WASM }];
  let completed = 0;
  w.override({
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: () => { completed += 1; return true; },
    cancelM68kWasmJitCompile: () => true,
    flushSaves: async () => {},
    free() {},
  });
  w.context.__exports = fakeM68kJitExports();
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  await w.send('frame');
  await w.send('shutdown');
  resolveCompile({});
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.equal(completed, 0);
  assert.equal(w.context.self.systemlessM68kJitRun(1, 0, 0), 0);
});

test('m68k wasm JIT installs compiled regions into growable WebAssembly.Table before completeCompile and recycles retired slots', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  const table = new WebAssembly.Table({ initial: 0, element: 'anyfunc' });
  const events = [];
  let queued = [{ id: 21, wasmBytes: MINIMAL_RUN_42_WASM }];
  let retired = [];
  let tableMode = null;
  let enabledCalls = [];
  w.override({
    setM68kWasmJitTableDispatch: v => { tableMode = v; },
    setM68kWasmJitEnabled: v => { enabledCalls.push(v); return true; },
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => { const out = retired; retired = []; return out; },
    completeM68kWasmJitCompile: (id, slot) => {
      // Ordering invariant: slot must already contain the compiled export and never be 0.
      assert.ok(slot > 0, `expected non-zero slot, got ${slot}`);
      const fn = table.get(slot);
      assert.equal(typeof fn, 'function');
      assert.equal(fn(0, 0), 42);
      events.push([id, slot]);
      return true;
    },
    cancelM68kWasmJitCompile: () => true,
  });
  w.context.__exports = { ...fakeM68kJitExports(), __indirect_function_table: table };
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, true);
  assert.deepEqual(enabledCalls, [true]);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (events.length < 1 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(events.length, 1);
  const firstSlot = events[0][1];
  assert.equal(table.get(firstSlot)(0, 0), 42);

  // Duplicate retire must clear slot once and recycle it without double-free.
  retired = [firstSlot, firstSlot];
  queued = [{ id: 22, wasmBytes: MINIMAL_RUN_42_WASM }];
  await w.send('frame');
  while (events.length < 2 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(events[1][1], firstSlot, 'retired table slot must be recycled');
  assert.equal(table.get(firstSlot)(0, 0), 42);

  // stopM68kWasmJit disables JIT on machine before clearing slots.
  vm.runInContext('stopM68kWasmJit()', w.context);
  assert.deepEqual(enabledCalls, [true, false]);
  assert.equal(table.get(firstSlot), null);
});

test('m68k wasm JIT rolls back table slots on stale reject or completeCompile throw and falls back on non-growable table', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  // Non-growable table (maximum === initial) must fall back to JS trampoline.
  const fixedTable = new WebAssembly.Table({ initial: 1, maximum: 1, element: 'anyfunc' });
  let tableMode = null;
  w.override({
    setM68kWasmJitTableDispatch: v => { tableMode = v; },
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => [],
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: () => false,
    cancelM68kWasmJitCompile: () => true,
  });
  w.context.__exports = { ...fakeM68kJitExports(), __indirect_function_table: fixedTable };
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, false);

  // Growable table: stale reject + throw rollback + free-list reuse.
  const growTable = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  let queued = [
    { id: 31, wasmBytes: MINIMAL_RUN_42_WASM },
    { id: 32, wasmBytes: MINIMAL_RUN_42_WASM },
  ];
  const cancelled = [];
  let seen = 0;
  w.override({
    setM68kWasmJitTableDispatch: v => { tableMode = v; },
    setM68kWasmJitEnabled: () => true,
    takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takeM68kWasmJitRetired: () => [],
    completeM68kWasmJitCompile: (id, slot) => {
      seen += 1;
      if (id === 31) return false;
      throw new Error('simulated completeCompile failure');
    },
    cancelM68kWasmJitCompile: id => { cancelled.push(id); return true; },
  });
  w.context.__exports = { ...fakeM68kJitExports(), __indirect_function_table: growTable };
  vm.runInContext('startM68kWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, true);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while ((seen < 2 || cancelled.length < 1) && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(seen, 2);
  assert.deepEqual(cancelled, [32]);
  for (let i = 0; i < growTable.length; i += 1) {
    assert.equal(growTable.get(i), null, `slot ${i} must be cleared after reject/throw rollback`);
  }
});

function bootableWorker({ wasmExports, createMachine, globals = {} }) {
  const messages = [];
  const bindings = {
    default: async () => wasmExports,
    WorkerMachine: {
      runtimeProtocolVersion: () => 9,
      create: async (...args) => createMachine(...args),
    },
  };
  const context = vm.createContext({
    URL,
    Uint8Array,
    WebAssembly,
    loadModule: async () => bindings,
    ...globals,
    self: {
      location: { href: 'https://example.test/emulator-worker.js?runtime=test' },
      postMessage(message) { messages.push(message); },
    },
    performance: { now: () => 0 },
  });
  vm.runInContext(
    fs.readFileSync(path.join(__dirname, '../src/emulator-worker.js'), 'utf8')
      .replace('await import(message.moduleUrl)', 'await loadModule(message.moduleUrl)'),
    context,
  );
  return {
    context,
    messages,
    send: (type, fields = {}) => context.self.onmessage({ data: { type, generation: 1, ...fields } }),
    boot: (fields = {}) => context.self.onmessage({
      data: {
        type: 'boot',
        generation: 1,
        protocolVersion: 9,
        moduleUrl: 'https://example.test/systemless.js',
        wasmUrl: 'https://example.test/systemless_bg.wasm',
        gameBytes: new ArrayBuffer(4),
        config: '{}',
        pluginForks: [],
        ...fields,
      },
    }),
  };
}

test('worker boot keeps m68k wasm JIT disabled when m68kWasmJit is omitted or false', async () => {
  for (const bootFields of [{}, { m68kWasmJit: false }]) {
    const enabledCalls = [];
    let tableDispatchCalls = 0;
    let takeCompilesCalls = 0;
    const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
    const w = bootableWorker({
      wasmExports: { ...fakeM68kJitExports(), __indirect_function_table: table },
      createMachine: () => ({
        takeDiscChanges: () => undefined,
        saveFilesVersion: () => '0',
        saveFiles: () => [],
        setM68kWasmJitTableDispatch: () => { tableDispatchCalls += 1; },
        setM68kWasmJitEnabled: v => { enabledCalls.push(v); return true; },
        takeM68kWasmJitCompiles: () => { takeCompilesCalls += 1; return []; },
        takeM68kWasmJitRetired: () => [],
        completeM68kWasmJitCompile: () => { throw new Error('must not compile when disabled'); },
        cancelM68kWasmJitCompile: () => true,
        runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
        flushSaves: async () => {},
        free() {},
      }),
    });

    await w.boot(bootFields);
    assert.ok(w.messages.some(m => m.type === 'ready'), 'boot must publish ready');
    assert.deepEqual(enabledCalls, [false]);
    assert.equal(tableDispatchCalls, 0);

    await w.send('frame');
    assert.equal(takeCompilesCalls, 0);

    await w.send('shutdown');
    assert.ok(w.messages.some(m => m.type === 'stopped'));
  }
});

test('worker boot with m68kWasmJit enabled compiles, installs, executes a hot-loop region, and cleans up on shutdown', async () => {
  const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  const enabledCalls = [];
  let tableMode = null;
  let queued = [{ id: 101, wasmBytes: MINIMAL_RUN_42_WASM }];
  let installedSlot = null;
  let regionRuns = 0;
  let lastRegionResult = 0;

  const w = bootableWorker({
    wasmExports: { ...fakeM68kJitExports(), __indirect_function_table: table },
    createMachine: () => ({
      takeDiscChanges: () => undefined,
      saveFilesVersion: () => '0',
      saveFiles: () => [],
      m68kWasmJitFunctionTable: () => table,
      setM68kWasmJitTableDispatch: v => { tableMode = v; },
      setM68kWasmJitEnabled: v => { enabledCalls.push(v); return true; },
      takeM68kWasmJitCompiles: () => { const out = queued; queued = []; return out; },
      takeM68kWasmJitRetired: () => [],
      completeM68kWasmJitCompile: (id, slot) => {
        assert.equal(id, 101);
        assert.ok(slot > 0);
        installedSlot = slot;
        return true;
      },
      cancelM68kWasmJitCompile: () => true,
      runFrame: () => {
        if (installedSlot !== null) {
          const fn = table.get(installedSlot);
          assert.equal(typeof fn, 'function');
          lastRegionResult = fn(0, 0);
          regionRuns += 1;
        }
        return { lastSteps: 2048, guestTick: regionRuns + 1, running: true, uiTracking: false };
      },
      flushSaves: async () => {},
      free() {},
    }),
  });

  await w.boot({ m68kWasmJit: true });
  assert.ok(w.messages.some(m => m.type === 'ready'));
  assert.equal(tableMode, true);
  assert.deepEqual(enabledCalls, [true]);

  // Frame 1 pumps and asynchronously compiles + installs the queued region.
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (installedSlot === null && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.ok(installedSlot !== null && installedSlot > 0, 'region must be installed into table');

  // Frame 2 dispatches and executes the installed region from the function table.
  await w.send('frame');
  assert.equal(regionRuns, 1);
  assert.equal(lastRegionResult, 42);

  // Shutdown disables JIT before clearing the table slot.
  await w.send('shutdown');
  assert.deepEqual(enabledCalls, [true, false]);
  assert.equal(table.get(installedSlot), null);
  assert.ok(w.messages.some(m => m.type === 'stopped'));
});

function fakePpcJitExports() {
  const noop = () => 0;
  return {
    memory: new WebAssembly.Memory({ initial: 1 }),
    ppc_wasm_jit_lbz: noop,
    ppc_wasm_jit_lhz: noop,
    ppc_wasm_jit_lha: noop,
    ppc_wasm_jit_lwz: noop,
    ppc_wasm_jit_stb: noop,
    ppc_wasm_jit_sth: noop,
    ppc_wasm_jit_stw: noop,
    ppc_wasm_jit_step: noop,
    ppc_wasm_jit_code_changed: noop,
  };
}

test('PPC wasm JIT compiles queued regions asynchronously and dispatches installed handles', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  const installed = [];
  let queued = [{ id: 7, wasmBytes: MINIMAL_RUN_42_WASM }];
  let retired = [];
  let enabled = false;
  w.override({
    setPpcWasmJitEnabled: v => { enabled = v; return true; },
    takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takePpcWasmJitRetired: () => { const out = retired; retired = []; return out; },
    completePpcWasmJitCompile: (id, handle) => { installed.push([id, handle]); return true; },
  });
  w.context.__exports = fakePpcJitExports();
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  assert.equal(enabled, true);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (installed.length === 0 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(installed, [[7, 1]]);
  assert.equal(w.context.self.systemlessPpcJitRun(1, 0, 0), 42);

  // Retiring the handle on the next frame releases its dispatch slot.
  retired = [1];
  queued = [{ id: 8, wasmBytes: MINIMAL_RUN_42_WASM }];
  await w.send('frame');
  assert.equal(w.context.self.systemlessPpcJitRun(1, 0, 0), 0);
  const retryDeadline = Date.now() + 2000;
  while (installed.length < 2 && Date.now() < retryDeadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(installed, [[7, 1], [8, 2]]);
  assert.equal(vm.runInContext('Object.keys(ppcWasmJit.runs).filter(key => key !== \'0\').length', w.context), 1);
});

test('PPC wasm JIT discards stale compile results without installing dispatch handles', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  let queued = [{ id: 9, wasmBytes: MINIMAL_RUN_42_WASM }];
  let completed = 0;
  w.override({
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: () => { completed += 1; return false; },
  });
  w.context.__exports = fakePpcJitExports();
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (completed === 0 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(completed, 1);
  assert.equal(w.context.self.systemlessPpcJitRun(1, 0, 0), 0);
});

test('PPC wasm JIT cancels a valid module without a run export before installation', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  // An empty module compiles and instantiates successfully.
  const empty = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
  let queued = [{ id: 17, wasmBytes: empty }];
  const calls = [];
  w.override({
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => queued.splice(0),
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: id => { calls.push(['complete', id]); return true; },
    cancelPpcWasmJitCompile: id => { calls.push(['cancel', id]); return true; },
  });
  w.context.__exports = fakePpcJitExports();
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (!calls.length && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(calls, [['cancel', 17]]);
});

test('PPC wasm JIT cancels a valid module with an incompatible run signature before installation', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  // Same arity, but the first pointer is i64 instead of i32.
  const wrongType = MINIMAL_RUN_42_WASM.slice();
  wrongType[13] = 0x7e;
  assert.equal(WebAssembly.validate(wrongType), true);
  let queued = [{ id: 17, wasmBytes: wrongType }];
  const calls = [];
  w.override({
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => queued.splice(0),
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: id => { calls.push(['complete', id]); return true; },
    cancelPpcWasmJitCompile: id => { calls.push(['cancel', id]); return true; },
  });
  w.context.__exports = fakePpcJitExports();
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (!calls.length && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual(calls, [['cancel', 17]]);
});

test('PPC wasm JIT cancels pending compiles and clears handles on shutdown', async () => {
  let resolveCompile;
  const fakeWasm = {
    compile: () => new Promise(resolve => { resolveCompile = resolve; }),
    instantiate: async () => ({ exports: { run: () => 99 } }),
  };
  const w = worker(() => 1, 6, false, { globals: { WebAssembly: fakeWasm } });
  let queued = [{ id: 11, wasmBytes: MINIMAL_RUN_42_WASM }];
  let completed = 0;
  w.override({
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: () => { completed += 1; return true; },
    flushSaves: async () => {},
    free() {},
  });
  w.context.__exports = fakePpcJitExports();
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  await w.send('frame');
  await w.send('shutdown');
  resolveCompile({});
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.equal(completed, 0);
  assert.equal(w.context.self.systemlessPpcJitRun(1, 0, 0), 0);
});

test('PPC wasm JIT installs compiled regions into growable WebAssembly.Table before completeCompile and recycles retired slots', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  const table = new WebAssembly.Table({ initial: 0, element: 'anyfunc' });
  const events = [];
  let queued = [{ id: 21, wasmBytes: MINIMAL_RUN_42_WASM }];
  let retired = [];
  let tableMode = null;
  let enabledCalls = [];
  w.override({
    setPpcWasmJitTableDispatch: v => { tableMode = v; },
    setPpcWasmJitEnabled: v => { enabledCalls.push(v); return true; },
    takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takePpcWasmJitRetired: () => { const out = retired; retired = []; return out; },
    completePpcWasmJitCompile: (id, slot) => {
      assert.ok(slot > 0, `expected non-zero slot, got ${slot}`);
      const fn = table.get(slot);
      assert.equal(typeof fn, 'function');
      assert.equal(fn(0, 0), 42);
      events.push([id, slot]);
      return true;
    },
    cancelPpcWasmJitCompile: () => true,
  });
  w.context.__exports = { ...fakePpcJitExports(), __indirect_function_table: table };
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, true);
  assert.deepEqual(enabledCalls, [true]);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (events.length < 1 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(events.length, 1);
  const firstSlot = events[0][1];
  assert.equal(table.get(firstSlot)(0, 0), 42);

  retired = [firstSlot, firstSlot];
  queued = [{ id: 22, wasmBytes: MINIMAL_RUN_42_WASM }];
  await w.send('frame');
  while (events.length < 2 && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(events[1][1], firstSlot, 'retired table slot must be recycled');
  assert.equal(table.get(firstSlot)(0, 0), 42);

  vm.runInContext('stopPpcWasmJit()', w.context);
  assert.deepEqual(enabledCalls, [true, false]);
  assert.equal(table.get(firstSlot), null);
});

test('PPC wasm JIT rolls back table slots on stale reject or completeCompile throw and falls back on non-growable table', async () => {
  const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
  const fixedTable = new WebAssembly.Table({ initial: 1, maximum: 1, element: 'anyfunc' });
  let tableMode = null;
  w.override({
    setPpcWasmJitTableDispatch: v => { tableMode = v; },
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => [],
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: () => false,
    cancelPpcWasmJitCompile: () => true,
  });
  w.context.__exports = { ...fakePpcJitExports(), __indirect_function_table: fixedTable };
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, false);

  const growTable = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  let queued = [
    { id: 31, wasmBytes: MINIMAL_RUN_42_WASM },
    { id: 32, wasmBytes: MINIMAL_RUN_42_WASM },
  ];
  const cancelled = [];
  let seen = 0;
  w.override({
    setPpcWasmJitTableDispatch: v => { tableMode = v; },
    setPpcWasmJitEnabled: () => true,
    takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
    takePpcWasmJitRetired: () => [],
    completePpcWasmJitCompile: (id) => {
      seen += 1;
      if (id === 31) return false;
      throw new Error('simulated completeCompile failure');
    },
    cancelPpcWasmJitCompile: id => { cancelled.push(id); return true; },
  });
  w.context.__exports = { ...fakePpcJitExports(), __indirect_function_table: growTable };
  vm.runInContext('startPpcWasmJit(__exports, true)', w.context);
  assert.equal(tableMode, true);
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while ((seen < 2 || cancelled.length < 1) && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.equal(seen, 2);
  assert.deepEqual(cancelled, [32]);
  for (let i = 0; i < growTable.length; i += 1) {
    assert.equal(growTable.get(i), null, `slot ${i} must be cleared after reject/throw rollback`);
  }
});

test('worker boot keeps PPC wasm JIT disabled when ppcWasmJit is omitted or false', async () => {
  for (const bootFields of [{}, { ppcWasmJit: false }]) {
    const enabledCalls = [];
    let tableDispatchCalls = 0;
    let takeCompilesCalls = 0;
    const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
    const w = bootableWorker({
      wasmExports: { ...fakePpcJitExports(), __indirect_function_table: table },
      createMachine: () => ({
        saveFilesVersion: () => '0',
        saveFiles: () => [],
        setPpcWasmJitTableDispatch: () => { tableDispatchCalls += 1; },
        setPpcWasmJitEnabled: v => { enabledCalls.push(v); return true; },
        takePpcWasmJitCompiles: () => { takeCompilesCalls += 1; return []; },
        takePpcWasmJitRetired: () => [],
        completePpcWasmJitCompile: () => { throw new Error('must not compile when disabled'); },
        cancelPpcWasmJitCompile: () => true,
        takeDiscChanges: () => undefined,
        runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
        flushSaves: async () => {},
        free() {},
      }),
    });

    await w.boot(bootFields);
    assert.ok(w.messages.some(m => m.type === 'ready'), 'boot must publish ready');
    assert.deepEqual(enabledCalls, [false]);
    assert.equal(tableDispatchCalls, 0);

    await w.send('frame');
    assert.equal(takeCompilesCalls, 0);

    await w.send('shutdown');
    assert.ok(w.messages.some(m => m.type === 'stopped'));
  }
});

test('worker boot with ppcWasmJit enabled compiles, installs, executes a hot-loop region, and cleans up on shutdown', async () => {
  const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  const enabledCalls = [];
  let tableMode = null;
  let queued = [{ id: 201, wasmBytes: MINIMAL_RUN_42_WASM }];
  let installedSlot = null;
  let regionRuns = 0;
  let lastRegionResult = 0;

  const w = bootableWorker({
    wasmExports: { ...fakePpcJitExports(), __indirect_function_table: table },
    createMachine: () => ({
      saveFilesVersion: () => '0',
      saveFiles: () => [],
      ppcWasmJitFunctionTable: () => table,
      setPpcWasmJitTableDispatch: v => { tableMode = v; },
      setPpcWasmJitEnabled: v => { enabledCalls.push(v); return true; },
      takePpcWasmJitCompiles: () => { const out = queued; queued = []; return out; },
      takePpcWasmJitRetired: () => [],
      completePpcWasmJitCompile: (id, slot) => {
        assert.equal(id, 201);
        assert.ok(slot > 0);
        installedSlot = slot;
        return true;
      },
      cancelPpcWasmJitCompile: () => true,
      takeDiscChanges: () => undefined,
      runFrame: () => {
        if (installedSlot !== null) {
          const fn = table.get(installedSlot);
          assert.equal(typeof fn, 'function');
          lastRegionResult = fn(0, 0);
          regionRuns += 1;
        }
        return { lastSteps: 2048, guestTick: regionRuns + 1, running: true, uiTracking: false };
      },
      flushSaves: async () => {},
      free() {},
    }),
  });

  await w.boot({ ppcWasmJit: true });
  assert.ok(w.messages.some(m => m.type === 'ready'));
  assert.equal(tableMode, true);
  assert.deepEqual(enabledCalls, [true]);

  // Frame 1 pumps and asynchronously compiles + installs the queued region.
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (installedSlot === null && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.ok(installedSlot !== null && installedSlot > 0, 'region must be installed into table');

  // Frame 2 dispatches and executes the installed region from the function table.
  await w.send('frame');
  assert.equal(regionRuns, 1);
  assert.equal(lastRegionResult, 42);

  // Shutdown disables JIT before clearing the table slot.
  await w.send('shutdown');
  assert.deepEqual(enabledCalls, [true, false]);
  assert.equal(table.get(installedSlot), null);
  assert.ok(w.messages.some(m => m.type === 'stopped'));
});

function makeMinimalRunConstWasm(value) {
  return new Uint8Array([
    0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x07, 0x01, 0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f,
    0x03, 0x02, 0x01, 0x00,
    0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00,
    0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, value & 0x7f, 0x0b,
  ]);
}

test('combined worker: both 68K and PPC wasm JIT off keeps both disabled and leaves table un-grown', async () => {
  for (const bootFields of [{}, { m68kWasmJit: false, ppcWasmJit: false }]) {
    const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
    const m68kEnabled = [];
    const ppcEnabled = [];
    let m68kTakeCompiles = 0;
    let ppcTakeCompiles = 0;

    const w = bootableWorker({
      wasmExports: {
        ...fakeM68kJitExports(),
        ...fakePpcJitExports(),
        __indirect_function_table: table,
      },
      createMachine: () => ({
        saveFilesVersion: () => '0',
        saveFiles: () => [],
        m68kWasmJitFunctionTable: () => table,
        ppcWasmJitFunctionTable: () => table,
        setM68kWasmJitTableDispatch: () => { throw new Error('must not configure 68K table when off'); },
        setPpcWasmJitTableDispatch: () => { throw new Error('must not configure PPC table when off'); },
        setM68kWasmJitEnabled: v => { m68kEnabled.push(v); return true; },
        setPpcWasmJitEnabled: v => { ppcEnabled.push(v); return true; },
        takeM68kWasmJitCompiles: () => { m68kTakeCompiles += 1; return []; },
        takePpcWasmJitCompiles: () => { ppcTakeCompiles += 1; return []; },
        takeM68kWasmJitRetired: () => [],
        takePpcWasmJitRetired: () => [],
        takeDiscChanges: () => undefined,
        runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
        flushSaves: async () => {},
        free() {},
      }),
    });

    await w.boot(bootFields);
    assert.ok(w.messages.some(m => m.type === 'ready'));
    assert.deepEqual(m68kEnabled, [false]);
    assert.deepEqual(ppcEnabled, [false]);
    assert.equal(table.length, 1, 'shared table must stay at original length when both switches are off');

    await w.send('frame');
    assert.equal(m68kTakeCompiles, 0);
    assert.equal(ppcTakeCompiles, 0);
    assert.equal(table.length, 1);

    await w.send('shutdown');
    assert.ok(w.messages.some(m => m.type === 'stopped'));
  }
});

test('combined worker: 68K wasm JIT on and PPC off compiles and executes only 68K', async () => {
  const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  const m68kEnabled = [];
  const ppcEnabled = [];
  let ppcTakeCompiles = 0;
  let m68kQueued = [{ id: 1, wasmBytes: MINIMAL_RUN_42_WASM }];
  let m68kSlot = null;

  const w = bootableWorker({
    wasmExports: {
      ...fakeM68kJitExports(),
      ...fakePpcJitExports(),
      __indirect_function_table: table,
    },
    createMachine: () => ({
      saveFilesVersion: () => '0',
      saveFiles: () => [],
      m68kWasmJitFunctionTable: () => table,
      ppcWasmJitFunctionTable: () => table,
      setM68kWasmJitTableDispatch: () => {},
      setPpcWasmJitTableDispatch: () => { throw new Error('must not configure PPC table when off'); },
      setM68kWasmJitEnabled: v => { m68kEnabled.push(v); return true; },
      setPpcWasmJitEnabled: v => { ppcEnabled.push(v); return true; },
      takeM68kWasmJitCompiles: () => { const out = m68kQueued; m68kQueued = []; return out; },
      takePpcWasmJitCompiles: () => { ppcTakeCompiles += 1; return []; },
      takeM68kWasmJitRetired: () => [],
      takePpcWasmJitRetired: () => [],
      completeM68kWasmJitCompile: (id, slot) => { assert.equal(id, 1); m68kSlot = slot; return true; },
      completePpcWasmJitCompile: () => { throw new Error('must not compile PPC when off'); },
      cancelM68kWasmJitCompile: () => true,
      cancelPpcWasmJitCompile: () => true,
      takeDiscChanges: () => undefined,
      runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
      flushSaves: async () => {},
      free() {},
    }),
  });

  await w.boot({ m68kWasmJit: true, ppcWasmJit: false });
  assert.deepEqual(m68kEnabled, [true]);
  assert.deepEqual(ppcEnabled, [false]);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (m68kSlot === null && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.ok(m68kSlot !== null && m68kSlot > 0);
  assert.equal(table.get(m68kSlot)(0, 0), 42);
  assert.equal(ppcTakeCompiles, 0);

  await w.send('shutdown');
  assert.deepEqual(m68kEnabled, [true, false]);
  assert.deepEqual(ppcEnabled, [false]);
  assert.equal(table.get(m68kSlot), null);
  assert.ok(w.messages.some(m => m.type === 'stopped'));
});

test('combined worker: 68K wasm JIT off and PPC on compiles and executes only PPC', async () => {
  const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  const m68kEnabled = [];
  const ppcEnabled = [];
  let m68kTakeCompiles = 0;
  let ppcQueued = [{ id: 1, wasmBytes: MINIMAL_RUN_42_WASM }];
  let ppcSlot = null;

  const w = bootableWorker({
    wasmExports: {
      ...fakeM68kJitExports(),
      ...fakePpcJitExports(),
      __indirect_function_table: table,
    },
    createMachine: () => ({
      saveFilesVersion: () => '0',
      saveFiles: () => [],
      m68kWasmJitFunctionTable: () => table,
      ppcWasmJitFunctionTable: () => table,
      setM68kWasmJitTableDispatch: () => { throw new Error('must not configure 68K table when off'); },
      setPpcWasmJitTableDispatch: () => {},
      setM68kWasmJitEnabled: v => { m68kEnabled.push(v); return true; },
      setPpcWasmJitEnabled: v => { ppcEnabled.push(v); return true; },
      takeM68kWasmJitCompiles: () => { m68kTakeCompiles += 1; return []; },
      takePpcWasmJitCompiles: () => { const out = ppcQueued; ppcQueued = []; return out; },
      takeM68kWasmJitRetired: () => [],
      takePpcWasmJitRetired: () => [],
      completeM68kWasmJitCompile: () => { throw new Error('must not compile 68K when off'); },
      completePpcWasmJitCompile: (id, slot) => { assert.equal(id, 1); ppcSlot = slot; return true; },
      cancelM68kWasmJitCompile: () => true,
      cancelPpcWasmJitCompile: () => true,
      takeDiscChanges: () => undefined,
      runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
      flushSaves: async () => {},
      free() {},
    }),
  });

  await w.boot({ m68kWasmJit: false, ppcWasmJit: true });
  assert.deepEqual(m68kEnabled, [false]);
  assert.deepEqual(ppcEnabled, [true]);

  await w.send('frame');
  const deadline = Date.now() + 2000;
  while (ppcSlot === null && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.ok(ppcSlot !== null && ppcSlot > 0);
  assert.equal(table.get(ppcSlot)(0, 0), 42);
  assert.equal(m68kTakeCompiles, 0);

  await w.send('shutdown');
  assert.deepEqual(m68kEnabled, [false]);
  assert.deepEqual(ppcEnabled, [true, false]);
  assert.equal(table.get(ppcSlot), null);
  assert.ok(w.messages.some(m => m.type === 'stopped'));
});

test('combined worker: both CPUs with colliding job ID 1 share one growable table and 68K retirement leaves PPC callable', async () => {
  const table = new WebAssembly.Table({ initial: 1, element: 'anyfunc' });
  const m68kEnabled = [];
  const ppcEnabled = [];
  let m68kQueued = [{ id: 1, wasmBytes: makeMinimalRunConstWasm(17) }];
  let ppcQueued = [{ id: 1, wasmBytes: MINIMAL_RUN_42_WASM }];
  let m68kRetired = [];
  let m68kSlot = null;
  let ppcSlot = null;

  const w = bootableWorker({
    wasmExports: {
      ...fakeM68kJitExports(),
      ...fakePpcJitExports(),
      __indirect_function_table: table,
    },
    createMachine: () => ({
      saveFilesVersion: () => '0',
      saveFiles: () => [],
      m68kWasmJitFunctionTable: () => table,
      ppcWasmJitFunctionTable: () => table,
      setM68kWasmJitTableDispatch: () => {},
      setPpcWasmJitTableDispatch: () => {},
      setM68kWasmJitEnabled: v => { m68kEnabled.push(v); return true; },
      setPpcWasmJitEnabled: v => { ppcEnabled.push(v); return true; },
      takeM68kWasmJitCompiles: () => { const out = m68kQueued; m68kQueued = []; return out; },
      takePpcWasmJitCompiles: () => { const out = ppcQueued; ppcQueued = []; return out; },
      takeM68kWasmJitRetired: () => { const out = m68kRetired; m68kRetired = []; return out; },
      takePpcWasmJitRetired: () => [],
      completeM68kWasmJitCompile: (id, slot) => { assert.equal(id, 1); m68kSlot = slot; return true; },
      completePpcWasmJitCompile: (id, slot) => { assert.equal(id, 1); ppcSlot = slot; return true; },
      cancelM68kWasmJitCompile: () => true,
      cancelPpcWasmJitCompile: () => true,
      takeDiscChanges: () => undefined,
      runFrame: () => ({ lastSteps: 100, guestTick: 1, running: true, uiTracking: false }),
      flushSaves: async () => {},
      free() {},
    }),
  });

  await w.boot({ m68kWasmJit: true, ppcWasmJit: true });
  assert.deepEqual(m68kEnabled, [true]);
  assert.deepEqual(ppcEnabled, [true]);

  // Frame 1 installs both job ID 1 regions into distinct slots of the shared table.
  await w.send('frame');
  const deadline = Date.now() + 2000;
  while ((m68kSlot === null || ppcSlot === null) && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.ok(m68kSlot !== null && m68kSlot > 0);
  assert.ok(ppcSlot !== null && ppcSlot > 0);
  assert.notEqual(m68kSlot, ppcSlot, '68K and PPC must receive distinct slots in the shared table');
  assert.equal(table.get(m68kSlot)(0, 0), 17);
  assert.equal(table.get(ppcSlot)(0, 0), 42);

  // Retiring the 68K slot clears only the 68K entry; PPC remains callable.
  m68kRetired = [m68kSlot];
  await w.send('frame');
  assert.equal(table.get(m68kSlot), null, 'retired 68K slot must be cleared');
  assert.equal(typeof table.get(ppcSlot), 'function', 'PPC slot must remain installed after 68K retirement');
  assert.equal(table.get(ppcSlot)(0, 0), 42);

  // Shutdown disables both sides and clears the remaining PPC slot.
  await w.send('shutdown');
  assert.deepEqual(m68kEnabled, [true, false]);
  assert.deepEqual(ppcEnabled, [true, false]);
  assert.equal(table.get(ppcSlot), null, 'shutdown must clear the remaining PPC slot');
  assert.ok(w.messages.some(m => m.type === 'stopped'));
});

test('disc commands publish the mounted list and busy removal leaves the guest running', async () => {
  const w = worker();
  const mounted = [[-2, 'Disc 1']];
  let changes;
  w.override({
    takeDiscChanges() { const result = changes; changes = undefined; return result; },
    insertDisc(bytes) {
      assert.deepEqual([...bytes], [10, 20]);
      changes = JSON.stringify(mounted);
    },
    removeDisc(reference) { assert.equal(reference, -2); throw 'volume is busy'; },
  });
  await w.send('insertDisc', { bytes: new Uint8Array([10, 20]).buffer });
  await w.send('removeDisc', { reference: -2 });
  await w.send('frame');
  assert.deepEqual(JSON.parse(w.messages[0].discs), mounted);
  assert.equal(w.messages[0].completed, true);
  assert.equal(w.messages[1].fatal, false);
  assert.match(w.messages[1].message, /volume is busy$/);
  assert.equal(w.messages[2].type, 'frame');

  changes = '[]'; // The guest unmounts the disc between host requests.
  await w.send('frame');
  assert.deepEqual(JSON.parse(w.messages[3].discs), []);
  assert.equal(w.messages[3].completed, undefined);
  assert.equal(w.messages[4].type, 'frame');
});

test('a Wasm trap during a disc command stops further guest execution', async () => {
  for (const operation of ['insertDisc', 'removeDisc']) {
    const w = worker(() => 1, 6, false, { globals: { WebAssembly } });
    w.override({
      [operation]() { throw new WebAssembly.RuntimeError('unreachable'); },
    });
    await w.send(operation, { bytes: new ArrayBuffer(1), reference: -2 });
    await w.send('frame');
    assert.equal(w.messages[0].operation, operation);
    assert.equal(w.messages[0].fatal, true);
    assert.equal(w.frames.length, 0);
  }
});

test('unexpected binding errors during disc changes stop the guest', async () => {
  for (const operation of ['insertDisc', 'removeDisc']) {
    const w = worker();
    w.override({
      [operation]() { throw new RangeError('Maximum call stack size exceeded'); },
    });
    await w.send(operation, { bytes: new ArrayBuffer(1), reference: -2 });
    await w.send('frame');
    assert.equal(w.messages[0].fatal, true);
    assert.equal(w.frames.length, 0);
  }
});
