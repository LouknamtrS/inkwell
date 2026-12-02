<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });
function submit() { form.post('/register'); }
</script>

<template>
    <Head title="Create account · InkWell" />
    <main class="flex min-h-screen items-center justify-center px-5 py-12">
        <section class="w-full max-w-md rounded-3xl border border-line bg-white p-8 shadow-sm sm:p-10">
            <Link href="/" class="font-editorial text-3xl font-bold text-leaf">inkwell.</Link>
            <p class="mt-8 text-xs font-bold uppercase tracking-[0.2em] text-leaf">Start your publication</p>
            <h1 class="mt-2 font-editorial text-4xl">Create an account</h1>
            <p class="mt-2 text-sm text-stone-500">Your ideas deserve a place to grow.</p>
            <form class="mt-8 space-y-5" @submit.prevent="submit">
                <div><label for="name" class="mb-2 block text-sm font-semibold">Name</label><input id="name" v-model="form.name" required autocomplete="name" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.name" class="mt-1 text-sm text-red-600">{{ form.errors.name }}</p></div>
                <div><label for="email" class="mb-2 block text-sm font-semibold">Email</label><input id="email" v-model="form.email" type="email" required autocomplete="email" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.email" class="mt-1 text-sm text-red-600">{{ form.errors.email }}</p></div>
                <div><label for="password" class="mb-2 block text-sm font-semibold">Password</label><input id="password" v-model="form.password" type="password" required autocomplete="new-password" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.password" class="mt-1 text-sm text-red-600">{{ form.errors.password }}</p></div>
                <div><label for="password_confirmation" class="mb-2 block text-sm font-semibold">Confirm password</label><input id="password_confirmation" v-model="form.password_confirmation" type="password" required autocomplete="new-password" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"></div>
                <button type="submit" :disabled="form.processing" class="w-full rounded-full bg-leaf px-5 py-3 font-semibold text-white hover:bg-leaf-dark disabled:opacity-50">{{ form.processing ? 'Creating…' : 'Create account' }}</button>
            </form>
            <p class="mt-7 text-center text-sm text-stone-500">Already have an account? <Link href="/login" class="font-semibold text-leaf hover:underline">Sign in</Link></p>
        </section>
    </main>
</template>
