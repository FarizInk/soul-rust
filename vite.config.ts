import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**', 'resources/css/**'],
    },
    // The Excalidraw island is React (.tsx) inside an otherwise Vue app.
    oxc: {
        jsx: {
            runtime: 'automatic',
            importSource: 'react',
        },
    },
    optimizeDeps: {
        include: ['react', 'react-dom', 'react-dom/client', 'react/jsx-runtime'],
    },
    plugins: lazyPlugins(() => [
        // Unit tests need neither the hot file nor the manifest, and the plugin refuses
        // to start a dev server (which Vitest is) when `CI` is set.
        !process.env.VITEST &&
            laravel({
                input: ['resources/js/app.ts', 'resources/js/excalidraw.ts'],
                refresh: ['resources/views/**'],
                // The Rust server uses HTTP by default.
                detectTls: false,
            }),
        inertia(),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
        tailwindcss(),
    ]),
    resolve: {
        alias: { '@': '/resources/js' },
        dedupe: ['react', 'react-dom', 'react-dom/client'],
    },
    server: {
        // Reachable from the host while Vite runs inside the dev container.
        host: '0.0.0.0',
        hmr: { host: 'localhost' },
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
    test: {
        environment: 'jsdom',
        include: ['resources/js/**/*.test.ts'],
        setupFiles: ['resources/js/test/setup.ts'],
    },
    build: {
        rolldownOptions: {
            output: {
                // Lucide and Reka are shared by nearly every page; one chunk each instead of
                // a copy inlined into many page chunks.
                manualChunks(id) {
                    if (id.includes('node_modules/@lucide/vue')) {
                        return 'lucide';
                    }
                    if (id.includes('node_modules/reka-ui')) {
                        return 'reka-ui';
                    }
                },
            },
        },
    },
});
