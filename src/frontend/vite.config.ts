import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react-swc";
import { config as dotenvConfig } from "dotenv";
import { defineConfig } from "vite";
import environment from "vite-plugin-environment";

dotenvConfig({ path: "../../.env" });

export default defineConfig({
	build: {
		emptyOutDir: true,
	},
	optimizeDeps: {
		esbuildOptions: {
			define: {
				global: "globalThis",
			},
		},
	},
	server: {
		proxy: {
			"/api": {
				target: "http://127.0.0.1:4943",
				changeOrigin: true,
			},
		},
	},
	plugins: [
		react(),
		tailwindcss(),
		environment("all", { prefix: "CANISTER_" }),
		environment("all", { prefix: "DFX_" }),
	],
	resolve: {
		alias: { "@": path.resolve(__dirname, "./src") },
		dedupe: ["@dfinity/agent"],
	},
});
