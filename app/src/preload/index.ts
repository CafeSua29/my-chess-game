import { contextBridge, ipcRenderer } from 'electron';
import {
  APP_EVENT_CHANNEL,
  COPY_IMAGE_CHANNEL,
  ENGINE_COMMAND_CHANNEL,
  HOST_REQUEST_CHANNEL,
  LADDER_COMMAND_CHANNEL,
  ONLINE_COMMAND_CHANNEL,
  type PageRect,
  REMOTE_REQUEST_CHANNEL,
  TAKE_IMAGE_CHANNEL,
  WINDOW_COMMAND_CHANNEL,
} from '../shared/ipc';
import type { EngineCommand, EngineStatus } from '../shared/engine';
import type { LadderCommand, LadderReply } from '../shared/ladder';
import type { AppEvent, OnlineCommand, OnlineReply } from '../shared/online';
import type { Request, Response } from '../shared/protocol/index';
import type { WindowCommand, WindowState } from '../shared/window';
import type { ChessApi } from './api';

// The game window gets nine capabilities: ask its own host, ask the room it joined, open/join/leave
// a room, look for a rated game, get or drop an engine (Pikafish, Stockfish), copy or take a picture of itself,
// change its own window, and hear events. It never talks to the network itself.
const api: ChessApi = {
  request: (req: Request): Promise<Response> => ipcRenderer.invoke(HOST_REQUEST_CHANNEL, req),
  remote: (req: Request): Promise<Response> => ipcRenderer.invoke(REMOTE_REQUEST_CHANNEL, req),
  online: (command: OnlineCommand): Promise<OnlineReply> => ipcRenderer.invoke(ONLINE_COMMAND_CHANNEL, command),
  ladder: (command: LadderCommand): Promise<LadderReply> => ipcRenderer.invoke(LADDER_COMMAND_CHANNEL, command),
  copyImage: (rect: PageRect): Promise<boolean> => ipcRenderer.invoke(COPY_IMAGE_CHANNEL, rect),
  engine: (command: EngineCommand): Promise<EngineStatus> => ipcRenderer.invoke(ENGINE_COMMAND_CHANNEL, command),
  takeImage: (rect: PageRect): Promise<Uint8Array | null> => ipcRenderer.invoke(TAKE_IMAGE_CHANNEL, rect),
  window: (command: WindowCommand): Promise<WindowState | null> => ipcRenderer.invoke(WINDOW_COMMAND_CHANNEL, command),
  onEvent: (listener: (event: AppEvent) => void): (() => void) => {
    const handler = (_event: Electron.IpcRendererEvent, payload: AppEvent): void => listener(payload);
    ipcRenderer.on(APP_EVENT_CHANNEL, handler);
    return () => {
      ipcRenderer.removeListener(APP_EVENT_CHANNEL, handler);
    };
  },
};

contextBridge.exposeInMainWorld('chess', api);
