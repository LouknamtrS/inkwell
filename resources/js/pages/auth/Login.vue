<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

defineProps<{ status?: string }>();

const form = useForm({ email: '', password: '', remember: false });
function submit() { form.post('/login'); }
</script>

<template>
    <Head title="Sign in · InkWell" />
    <main class="flex min-h-screen items-center justify-center px-5 py-12">
        <section class="w-full max-w-md rounded-3xl border border-line bg-white p-8 shadow-sm sm:p-10">
            <Link href="/" class="font-editorial text-3xl font-bold text-leaf">inkwell.</Link>
            <p class="mt-8 text-xs font-bold uppercase tracking-[0.2em] text-leaf">Welcome back</p>
            <h1 class="mt-2 font-editorial text-4xl">Sign in</h1>
            <p class="mt-2 text-sm text-stone-500">Continue writing and learning.</p>
            <p v-if="status" role="status" class="mt-5 rounded-xl bg-green-50 px-4 py-3 text-sm text-green-800">{{ status }}</p>
            <form class="mt-8 space-y-5" @submit.prevent="submit">
                <div><label for="email" class="mb-2 block text-sm font-semibold">Email</label><input id="email" v-model="form.email" type="email" required autofocus autocomplete="username" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.email" class="mt-1 text-sm text-red-600">{{ form.errors.email }}</p></div>
                <div><div class="mb-2 flex justify-between"><label for="password" class="text-sm font-semibold">Password</label><Link href="/forgot-password" class="text-xs text-leaf hover:underline">Forgot password?</Link></div><input id="password" v-model="form.password" type="password" required autocomplete="current-password" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.password" class="mt-1 text-sm text-red-600">{{ form.errors.password }}</p></div>
                <label class="flex items-center gap-2 text-sm text-stone-600"><input v-model="form.remember" type="checkbox" class="accent-leaf"> Remember me</label>
                <button type="submit" :disabled="form.processing" class="w-full rounded-full bg-leaf px-5 py-3 font-semibold text-white hover:bg-leaf-dark disabled:opacity-50">{{ form.processing ? 'Signing in…' : 'Sign in' }}</button>
            </form>
            <p class="mt-7 text-center text-sm text-stone-500">New to InkWell? <Link href="/register" class="font-semibold text-leaf hover:underline">Create an account</Link></p>
        </section>
    </main>
</template>
