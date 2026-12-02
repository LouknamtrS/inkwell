<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';

defineProps<{ status?: number; message?: string }>();
</script>

<template>
    <AppLayout>
        <section class="mx-auto max-w-xl py-16 text-center">
            <p class="text-xs font-bold uppercase tracking-[0.2em] text-leaf">InkWell</p>
            <h1 class="mt-4 font-editorial text-5xl">{{ status ?? 'Oops' }}</h1>
            <p class="mt-4 text-stone-600">{{ message || 'This page is unavailable or you do not have permission to view it.' }}</p>
            <Link href="/" class="mt-8 inline-flex rounded-full bg-leaf px-5 py-3 text-sm font-semibold text-white">Back to stories</Link>
        </section>
    </AppLayout>
</template>
