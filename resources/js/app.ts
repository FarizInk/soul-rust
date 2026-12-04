import { createInertiaApp, router } from '@inertiajs/vue3';
import { resolvePageComponent } from 'laravel-vite-plugin/inertia-helpers';
import type { DefineComponent } from 'vue';
import { createApp, h } from 'vue';
import '@fontsource-variable/space-grotesk';
import '@fontsource/ibm-plex-mono/400.css';
import '@fontsource/ibm-plex-mono/500.css';
import '../css/app.css';
import FlashMessage from './components/FlashMessage.vue';
import { initializePerformanceMode } from './composables/usePerformanceMode';
import { initTheme } from './composables/useTheme';
import { installNavigationSkeleton } from './lib/navigationSkeleton';

// App name that can be updated at runtime
let appName = import.meta.env.VITE_APP_NAME || 'Laravel';

void createInertiaApp({
    title: (title) => (title ? `${title} - ${appName}` : appName),
    resolve: (name) =>
        resolvePageComponent(`./pages/${name}.vue`, import.meta.glob<DefineComponent>('./pages/**/*.vue')),
    setup({ el, App, props, plugin }) {
        // Update appName from shared prop (runtime, from config('app.name'))
        const runtimeAppName = (props.initialPage.props as any).name;
        if (runtimeAppName) {
            appName = runtimeAppName;
            // Update document.title immediately
            document.title = appName;
        }

        createApp({
            render: () => [h(App, props), h(FlashMessage)],
        })
            .use(plugin)
            .mount(el!);
    },
    progress: {
        color: 'var(--accent)',
    },
});

// Keep the theme in sync on every page (system mode follows OS changes)...
initTheme();
installNavigationSkeleton();

// Apply performance mode on page load...
initializePerformanceMode();

// laravel-rust's dev server restarts after a Rust change; reload page props instead of the page.
if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
