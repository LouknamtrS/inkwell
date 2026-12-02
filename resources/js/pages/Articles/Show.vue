<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';

type Article = { id: number; user_id: number; title: string; excerpt: string | null; body: string; status: string; created_at: string };
defineProps<{ article: Article; reading_minutes: number }>();
</script>

<template>
    <AppLayout>
        <article class="mx-auto max-w-3xl">
            <Link href="/" class="text-sm text-leaf hover:underline">← Back to stories</Link>
            <header class="mt-9 border-b border-line pb-8">
                <p class="text-xs font-bold uppercase tracking-[0.22em] text-leaf">A story from InkWell</p>
                <h1 class="mt-5 font-editorial text-4xl leading-tight sm:text-6xl">{{ article.title }}</h1>
                <p v-if="article.excerpt" class="mt-6 text-lg leading-8 text-stone-600">{{ article.excerpt }}</p>
                <p class="mt-6 text-xs text-stone-500">{{ reading_minutes }} min read</p>
            </header>
            <div class="prose-body py-10 text-base text-stone-800 sm:text-lg">{{ article.body }}</div>
            <div class="border-t border-line pt-7"><Link href="/" class="text-sm font-semibold text-leaf hover:underline">Explore more stories →</Link></div>
        </article>
    </AppLayout>
</template>
