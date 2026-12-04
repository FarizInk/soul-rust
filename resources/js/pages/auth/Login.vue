<script setup lang="ts">
import { Form, Head } from '@inertiajs/vue3';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import AuthBase from '@/layouts/AuthLayout.vue';
import { store } from '@/routes/login';

defineProps<{
    status?: string;
}>();
</script>

<template>
    <AuthBase title="Welcome back" description="Enter your credentials to access your account">
        <Head title="Login" />

        <div
            v-if="status"
            class="bg-sunken text-accent-text mb-6 rounded-md p-4 text-center text-sm font-medium"
            role="status"
        >
            {{ status }}
        </div>

        <Form v-bind="store.form()" v-slot="{ errors, processing }" class="flex flex-col gap-6">
            <div class="grid gap-6">
                <div class="grid gap-2">
                    <Label for="email">Email address</Label>
                    <Input
                        id="email"
                        type="email"
                        required
                        autofocus
                        :tabindex="1"
                        autocomplete="email"
                        name="email"
                        placeholder="email@example.com"
                    />
                    <InputError :message="errors.email" />
                </div>

                <div class="grid gap-2">
                    <Label for="password">Password</Label>
                    <Input
                        id="password"
                        type="password"
                        required
                        :tabindex="2"
                        autocomplete="current-password"
                        name="password"
                        placeholder="Password"
                    />
                    <InputError :message="errors.password" />
                </div>

                <div class="flex items-center gap-3">
                    <Checkbox id="remember" name="remember" :tabindex="3" />
                    <Label for="remember" class="text-sm text-muted-foreground">Remember me</Label>
                </div>

                <Button type="submit" size="lg" class="mt-2 w-full" :tabindex="4" :disabled="processing">
                    <Spinner v-if="processing" />
                    Sign in
                </Button>
            </div>
        </Form>
    </AuthBase>
</template>
