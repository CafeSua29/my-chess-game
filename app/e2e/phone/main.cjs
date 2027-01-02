// An Electron app with one empty window: launch.mjs opens the page of the phones in it.
const path = require('node:path');
const { app, BrowserWindow, ipcMain } = require('electron');

app.setPath('userData', path.join(process.env.PHONE_PROFILE, 'user-data'));
ipcMain.handle('picture', async (event, { x, y, width, height }) => {
  const image = await event.sender.capturePage({ x, y, width, height });
  return image.toPNG().toString('base64');
});
void app.whenReady().then(() => {
  const window = new BrowserWindow({
    width: 1100,
    height: 1000,
    // The page finds the phone in `window`, as on a real one; frames in it do not.
    webPreferences: { preload: path.join(__dirname, 'preload.cjs'), contextIsolation: false, sandbox: false },
  });
  void window.loadURL('about:blank');
});
app.on('window-all-closed', () => app.quit());
