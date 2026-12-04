<script setup lang="ts">
import type { InertiaForm } from '@inertiajs/vue3';
import { Head } from '@inertiajs/vue3';
import NoteForm from '@/components/notes/NoteForm.vue';
import type { NoteFormData } from '@/components/notes/NoteForm.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import notesRoute from '@/routes/notes';
import type { NoteTag } from '@/types/notes';

defineProps<{ allTags: NoteTag[] }>();

const initial: NoteFormData = {
    name: '',
    link: '',
    description: '',
    is_public: false,
    is_favorite: false,
    tag_ids: [],
};
const submit = (form: InertiaForm<NoteFormData>) => form.post(notesRoute.store().url);
</script>

<template>
    <Head title="New note" />
    <FluidAppLayout width="wide">
        <NoteForm
            :initial="initial"
            :all-tags="allTags"
            heading="New note"
            :back-href="notesRoute.index().url"
            back-label="Notes"
            submit-label="Create note"
            @submit="submit"
        />
    </FluidAppLayout>
</template>
