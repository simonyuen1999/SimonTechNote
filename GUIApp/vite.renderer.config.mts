import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// Renderer configuration used by Electron Forge.
export default defineConfig({
  base: './',
  plugins: [react()],
});
