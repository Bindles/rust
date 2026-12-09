import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    const reload = () => router.reload();

    document.addEventListener('laravel:restarted', reload);
    import.meta.hot?.dispose(() => document.removeEventListener('laravel:restarted', reload));
}
