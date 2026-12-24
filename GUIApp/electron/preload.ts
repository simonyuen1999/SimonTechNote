import { contextBridge } from 'electron';

// The renderer only needs to know which desktop shell is hosting it.
// Keep Node.js and Electron APIs out of the page itself.
contextBridge.exposeInMainWorld('simonDesktop', { shell: 'electron' });
