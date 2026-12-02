<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
defineProps<{ status?: string }>();
const form = useForm({ email: '' });
function submit() { form.post('/forgot-password'); }
</script>

<template>
    <Head title="Reset password · InkWell" />
    <main class="flex min-h-screen items-center justify-center px-5 py-12">
        <section class="w-full max-w-md rounded-3xl border border-line bg-white p-8 shadow-sm sm:p-10">
            <Link href="/" class="font-editorial text-3xl font-bold text-leaf">inkwell.</Link>
            <h1 class="mt-8 font-editorial text-4xl">Forgot your password?</h1>
            <p class="mt-3 text-sm leading-6 text-stone-500">Enter the email address associated with your account. We will send a reset link if the account exists.</p>
            <p v-if="status" role="status" class="mt-5 rounded-xl bg-green-50 px-4 py-3 text-sm text-green-800">{{ status }}</p>
            <form class="mt-8 space-y-5" @submit.prevent="submit">
                <div><label for="email" class="mb-2 block text-sm font-semibold">Email</label><input id="email" v-model="form.email" type="email" required autocomplete="email" class="w-full rounded-xl border border-line px-4 py-3 outline-none focus:border-leaf"><p v-if="form.errors.email" class="mt-1 text-sm text-red-600">{{ form.errors.email }}</p></div>
                <button type="submit" :disabled="form.processing" class="w-full rounded-full bg-leaf px-5 py-3 font-semibold text-white hover:bg-leaf-dark disabled:opacity-50">Send reset link</button>
            </form>
            <p class="mt-7 text-center text-sm"><Link href="/login" class="font-semibold text-leaf hover:underline">Back to sign in</Link></p>
        </section>
    </main>
</template>
