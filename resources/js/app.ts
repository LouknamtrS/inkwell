import { createInertiaApp } from '@inertiajs/vue3';
import { createApp, h, type Component } from 'vue';
import '../css/app.css';

const pages = import.meta.glob('./pages/**/*.vue');

createInertiaApp({
    resolve: async (name) => {
        const importer = pages[`./pages/${name}.vue`];

        if (!importer) {
            throw new Error(`Unknown Inertia page: ${name}`);
        }

        const page = (await importer()) as { default: Component };
        return page.default;
    },
    setup({ el, App, props, plugin }) {
        createApp({ render: () => h(App, props) }).use(plugin).mount(el);
    },
    progress: {
        color: '#426b52',
    },
});
