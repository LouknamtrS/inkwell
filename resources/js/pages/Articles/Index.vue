<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';

type ArticleSummary = { id: number; title: string; excerpt: string; reading_minutes: number; status: string };
defineProps<{ articles: ArticleSummary[] }>();
</script>

<template>
    <AppLayout>
        <section class="grid gap-10 border-b border-line pb-12 md:grid-cols-[1.2fr_0.8fr] md:items-end">
            <div>
                <p class="mb-4 text-xs font-bold uppercase tracking-[0.25em] text-leaf">Ideas worth sharing</p>
                <h1 class="max-w-2xl font-editorial text-5xl leading-[1.08] tracking-tight sm:text-7xl">Learn something.<br><span class="text-leaf">Write it down.</span></h1>
                <p class="mt-6 max-w-xl text-base leading-8 text-stone-600">A quiet corner of the internet for notes, discoveries, and ideas that deserve to be shared.</p>
            </div>
            <div class="flex flex-col items-start gap-3 md:items-end">
                <Link href="/stories/create" class="rounded-full bg-leaf px-6 py-3 text-sm font-semibold text-white hover:bg-leaf-dark">Start writing <span aria-hidden="true">↗</span></Link>
                <span class="text-xs text-stone-500">A personal learning publication</span>
            </div>
        </section>

        <section class="pt-10">
            <div class="mb-7 flex items-end justify-between">
                <div><p class="text-xs font-bold uppercase tracking-[0.2em] text-leaf">The latest</p><h2 class="mt-2 font-editorial text-3xl">Recent stories</h2></div>
                <span class="text-sm text-stone-500">{{ articles.length }} stories</span>
            </div>
            <div v-if="articles.length" class="grid gap-x-10 gap-y-9 md:grid-cols-2">
                <article v-for="article in articles" :key="article.id" class="border-t border-line pt-5">
                    <Link :href="`/stories/${article.id}`" class="group block">
                        <h3 class="font-editorial text-2xl leading-snug group-hover:text-leaf">{{ article.title }}</h3>
                        <p class="mt-3 line-clamp-3 text-sm leading-7 text-stone-600">{{ article.excerpt }}</p>
                        <p class="mt-5 text-xs text-stone-500">{{ article.reading_minutes }} min read <span class="mx-2">·</span> Read story ↗</p>
                    </Link>
                </article>
            </div>
            <div v-else class="rounded-2xl border border-dashed border-stone-300 px-6 py-16 text-center">
                <p class="font-editorial text-2xl">The first story is waiting to be written.</p>
                <p class="mt-2 text-sm text-stone-500">Create an account and publish what you are learning.</p>
                <Link href="/register" class="mt-6 inline-flex rounded-full bg-leaf px-5 py-2.5 text-sm font-semibold text-white">Create your account</Link>
            </div>
        </section>
    </AppLayout>
</template>
