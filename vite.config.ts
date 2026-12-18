import { defineConfig } from "vite";
import react from "@vitejs/plugin-react-swc";
import path from "path";
import { componentTagger } from "lovable-tagger";

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => ({
  server: {
    host: "::",
    port: 8080,
    proxy: {
      "^/api/dashboard/$": { target: process.env.KCET_RUST_URL || "http://127.0.0.1:4312", changeOrigin: false },
      "/api": { target: process.env.KCET_DJANGO_URL || "http://127.0.0.1:8000", changeOrigin: false },
    },
  },
  plugins: [
    react(),
    mode === 'development' &&
    componentTagger(),
  ].filter(Boolean),
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
}));
