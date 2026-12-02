<script setup lang="ts">
import { computed } from 'vue';
import { Link, useForm, usePage } from '@inertiajs/vue3';

type AuthUser = { name: string; email: string };
type SharedAuth = { user?: AuthUser | null };

const page = usePage();
const currentUser = computed(() => (page.props.auth as SharedAuth | undefined)?.user ?? null);
const logout = useForm({});

function signOut() {
    logout.post('/logout');
}
</script>

<template>
    <div class="min-h-screen bg-paper text-ink">
        <header class="border-b border-line bg-paper/95">
            <div class="mx-auto flex max-w-6xl items-center justify-between px-5 py-5 sm:px-8">
                <Link href="/" class="font-editorial text-3xl font-bold tracking-tight text-leaf">inkwell.</Link>
                <nav class="flex items-center gap-3 text-sm sm:gap-6">
                    <template v-if="currentUser">
                        <span class="hidden text-stone-500 sm:inline">{{ currentUser.name }}</span>
                        <Link href="/my/stories" class="hidden text-stone-600 hover:text-leaf sm:inline">My stories</Link>
                        <Link href="/stories/create" class="rounded-full bg-leaf px-4 py-2.5 font-semibold text-white transition hover:bg-leaf-dark">Write</Link>
                        <button type="button" class="text-stone-500 hover:text-ink" :disabled="logout.processing" @click="signOut">Sign out</button>
                    </template>
                    <template v-else>
                        <Link href="/login" class="text-stone-600 hover:text-leaf">Sign in</Link>
                        <Link href="/register" class="rounded-full bg-leaf px-4 py-2.5 font-semibold text-white transition hover:bg-leaf-dark">Join InkWell</Link>
                    </template>
                </nav>
            </div>
        </header>
        <main class="mx-auto max-w-6xl px-5 py-10 sm:px-8 sm:py-14">
            <slot />
        </main>
        <footer class="border-t border-line py-8 text-center text-xs text-stone-500">InkWell · A place to write what you learn.</footer>
    </div>
</template>
