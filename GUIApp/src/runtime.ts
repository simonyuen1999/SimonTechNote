export type AppRuntime = 'web' | 'electron' | 'tauri';

export function getRuntime(): AppRuntime {
  if (typeof window === 'undefined') {
    return 'web';
  }

  if (window.simonDesktop?.shell === 'electron') {
    return 'electron';
  }

  if ('__TAURI_INTERNALS__' in window) {
    return 'tauri';
  }

  return 'web';
}
