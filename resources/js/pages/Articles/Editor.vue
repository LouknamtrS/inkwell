<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';

type Article = { id: number; title: string; excerpt: string | null; body: string; status: string };
const props = defineProps<{ article: Article | null }>();
const form = useForm({
    title: props.article?.title ?? '',
    excerpt: props.article?.excerpt ?? '',
    body: props.article?.body ?? '',
});

function save() {
    if (props.article) form.put(`/my/stories/${props.article.id}`);
    else form.post('/stories');
}
</script>

<template>
    <AppLayout>
        <div class="mx-auto max-w-3xl">
            <Link href="/my/stories" class="text-sm text-leaf hover:underline">← My stories</Link>
            <div class="mt-7"><p class="text-xs font-bold uppercase tracking-[0.2em] text-leaf">The editor</p><h1 class="mt-2 font-editorial text-4xl">{{ article ? 'Edit your story' : 'Write a new story' }}</h1><p class="mt-2 text-sm text-stone-500">A clear idea, explained in your own words.</p></div>
            <form class="mt-9 space-y-6" @submit.prevent="save">
                <div><label for="title" class="mb-2 block text-sm font-semibold">Title</label><input id="title" v-model="form.title" maxlength="180" required class="w-full rounded-xl border border-line bg-white px-4 py-3 text-lg outline-none focus:border-leaf" placeholder="Give your story a title"><p v-if="form.errors.title" class="mt-1 text-sm text-red-600">{{ form.errors.title }}</p></div>
                <div><label for="excerpt" class="mb-2 block text-sm font-semibold">Short introduction <span class="font-normal text-stone-400">(optional)</span></label><textarea id="excerpt" v-model="form.excerpt" maxlength="300" rows="2" class="w-full rounded-xl border border-line bg-white px-4 py-3 outline-none focus:border-leaf" placeholder="What will readers learn?"></textarea><p v-if="form.errors.excerpt" class="mt-1 text-sm text-red-600">{{ form.errors.excerpt }}</p></div>
                <div><label for="body" class="mb-2 block text-sm font-semibold">Your story</label><textarea id="body" v-model="form.body" required rows="18" class="w-full resize-y rounded-xl border border-line bg-white px-4 py-4 leading-8 outline-none focus:border-leaf" placeholder="Start with what you discovered..."></textarea><p v-if="form.errors.body" class="mt-1 text-sm text-red-600">{{ form.errors.body }}</p></div>
                <div class="flex flex-col-reverse justify-between gap-3 border-t border-line pt-6 sm:flex-row sm:items-center"><p class="text-xs text-stone-500">Save as a draft first. You can publish from My stories.</p><button type="submit" :disabled="form.processing" class="rounded-full bg-leaf px-6 py-3 text-sm font-semibold text-white hover:bg-leaf-dark disabled:opacity-50">{{ form.processing ? 'Saving…' : 'Save draft' }}</button></div>
            </form>
        </div>
    </AppLayout>
</template>
