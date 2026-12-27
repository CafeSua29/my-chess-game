import { contextBridge, ipcRenderer } from 'electron';
import { NET_COMMAND_CHANNEL, NET_MESSAGE_CHANNEL } from '../shared/ipc';
import type { NetCommand, NetMessage } from '../shared/online';
import type { NetApi } from './api';

// The hidden network window hears commands from main and reports back; nothing else.
const api: NetApi = {
  onCommand: (listener: (command: NetCommand) => void): void => {
    ipcRenderer.on(NET_COMMAND_CHANNEL, (_event, command: NetCommand) => listener(command));
  },
  send: (message: NetMessage): void => ipcRenderer.send(NET_MESSAGE_CHANNEL, message),
};

contextBridge.exposeInMainWorld('net', api);
