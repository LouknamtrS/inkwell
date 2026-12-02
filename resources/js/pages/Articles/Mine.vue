<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';

type ArticleSummary = { id: number; title: string; excerpt: string; reading_minutes: number; status: string };
defineProps<{ articles: ArticleSummary[] }>();

function publish(id: number) {
    useForm({}).post(`/my/stories/${id}/publish`);
}
function remove(id: number) {
    if (window.confirm('Delete this story permanently?')) useForm({}).delete(`/my/stories/${id}`);
}
</script>

<template>
    <AppLayout>
        <div class="flex flex-col justify-between gap-5 sm:flex-row sm:items-end">
            <div><p class="text-xs font-bold uppercase tracking-[0.2em] text-leaf">Your workspace</p><h1 class="mt-2 font-editorial text-4xl">My stories</h1><p class="mt-2 text-sm text-stone-500">Draft, edit, publish, and manage your writing.</p></div>
            <Link href="/stories/create" class="rounded-full bg-leaf px-5 py-3 text-sm font-semibold text-white hover:bg-leaf-dark">New story +</Link>
        </div>
        <div v-if="articles.length" class="mt-10 divide-y divide-line border-y border-line">
            <article v-for="article in articles" :key="article.id" class="flex flex-col gap-4 py-6 sm:flex-row sm:items-center sm:justify-between">
                <div class="min-w-0"><div class="mb-2 flex items-center gap-2"><span class="rounded-full px-2.5 py-1 text-[10px] font-bold uppercase tracking-wider" :class="article.status === 'published' ? 'bg-green-100 text-green-800' : 'bg-amber-100 text-amber-800'">{{ article.status }}</span><span class="text-xs text-stone-500">{{ article.reading_minutes }} min read</span></div><h2 class="truncate font-editorial text-2xl">{{ article.title }}</h2><p class="mt-1 truncate text-sm text-stone-500">{{ article.excerpt }}</p></div>
                <div class="flex shrink-0 items-center gap-4 text-sm"><Link :href="`/my/stories/${article.id}/edit`" class="font-semibold text-leaf hover:underline">Edit</Link><Link v-if="article.status === 'published'" :href="`/stories/${article.id}`" class="text-stone-500 hover:text-ink">View</Link><button v-else class="text-leaf hover:underline" @click="publish(article.id)">Publish</button><button class="text-red-600 hover:underline" @click="remove(article.id)">Delete</button></div>
            </article>
        </div>
        <div v-else class="mt-10 rounded-2xl border border-dashed border-stone-300 px-6 py-16 text-center"><p class="font-editorial text-2xl">Your writing starts here.</p><p class="mt-2 text-sm text-stone-500">Create a draft and publish it whenever you are ready.</p></div>
    </AppLayout>
</template>
