// The native side of a phone for the page in out/mobile, made of what this computer has: chess-host as a
// process, files in the folder of the test. Capacitor finds its plugins in `window.Capacitor` the same way
// on a phone. What the page shares or copies is kept in `window.phone` for the test to look at.
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const readline = require('node:readline');
const { ipcRenderer } = require('electron');

const kept = path.join(process.env.PHONE_PROFILE, 'kept');
const listeners = [];
const phone = { shared: [], copied: 0, left: false, tell };
let host = null;

function tell(plugin, event, said) {
  for (const heard of listeners) if (heard.plugin === plugin && heard.event === event) heard.callback(said);
}

function endHost() {
  host?.stdin.end();
  host = null;
}

const FogChess = {
  environment: () => Object.fromEntries(Object.entries(process.env).filter(([name]) => name.startsWith('FOG_CHESS_'))),
  openHost({ run }) {
    endHost();
    const started = spawn(process.env.PHONE_HOST, JSON.parse(process.env.PHONE_HOST_ARGS), { windowsHide: true });
    host = started;
    readline.createInterface({ input: started.stdout }).on('line', (line) => tell('FogChess', 'line', { run, line }));
    started.stderr.pipe(process.stderr);
    started.on('exit', (code) => tell('FogChess', 'gone', { run, reason: `exit code ${code}` }));
  },
  sendToHost({ line }) {
    if (!host) throw new Error('no host runs');
    host.stdin.write(`${line}\n`);
  },
  closeHost: endHost,
  readFile({ name }) {
    const file = path.join(kept, name);
    return fs.existsSync(file) ? { text: fs.readFileSync(file, 'utf8') } : {};
  },
  writeFile({ name, text }) {
    fs.mkdirSync(kept, { recursive: true });
    if (text === undefined) fs.rmSync(path.join(kept, name), { force: true });
    else fs.writeFileSync(path.join(kept, name), text);
  },
  takeImage: async (rect) => ({ png: await ipcRenderer.invoke('picture', rect) }),
  copyImage() {
    phone.copied += 1;
  },
  shareFile(file) {
    phone.shared.push(file);
  },
};
const App = {
  exitApp() {
    phone.left = true;
  },
};
const plugins = { FogChess, App };

if (process.isMainFrame) {
  window.addEventListener('beforeunload', endHost);
  window.phone = phone;
  window.CapacitorCustomPlatform = { name: process.env.PHONE_SYSTEM };
  window.Capacitor = {
    PluginHeaders: Object.entries(plugins).map(([name, calls]) => ({
      name,
      methods: [
        ...Object.keys(calls).map((call) => ({ name: call, rtype: 'promise' })),
        { name: 'addListener', rtype: 'callback' },
      ],
    })),
    // Copied both ways, as everything that passes between a page and an app is.
    nativePromise: async (plugin, call, options) =>
      structuredClone(await plugins[plugin][call](structuredClone(options))) ?? {},
    nativeCallback(plugin, _call, { eventName }, callback) {
      listeners.push({ plugin, event: eventName, callback });
      return String(listeners.length);
    },
  };
}
