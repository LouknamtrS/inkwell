<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';
</script>

<template>
    <AppLayout>
        <div class="mx-auto max-w-3xl rounded-3xl border border-line bg-white p-8 sm:p-12">
            <p class="text-xs font-bold uppercase tracking-[0.2em] text-leaf">Your InkWell</p>
            <h1 class="mt-3 font-editorial text-4xl sm:text-5xl">Make room for ideas.</h1>
            <p class="mt-5 max-w-xl leading-7 text-stone-600">Write down what you are learning, shape it into a story, and share it with other curious people.</p>
            <div class="mt-8 flex flex-wrap gap-3"><Link href="/stories/create" class="rounded-full bg-leaf px-5 py-3 text-sm font-semibold text-white hover:bg-leaf-dark">Write a story</Link><Link href="/my/stories" class="rounded-full border border-line px-5 py-3 text-sm font-semibold hover:border-leaf hover:text-leaf">Manage my stories</Link></div>
        </div>
    </AppLayout>
</template>
