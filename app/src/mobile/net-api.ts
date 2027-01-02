import type { NetApi } from '../preload/api';

declare global {
  interface Window {
    /** Set by main.ts on the game page, for the network page in its frame. */
    netOfPhone?: NetApi;
  }
}

const api = (window.parent as Window).netOfPhone;
if (!api) throw new Error('the network page was opened without the game page');
window.net = api;
