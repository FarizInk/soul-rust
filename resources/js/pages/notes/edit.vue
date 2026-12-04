<script setup lang="ts">
import type { InertiaForm } from '@inertiajs/vue3';
import { Head } from '@inertiajs/vue3';
import NoteForm from '@/components/notes/NoteForm.vue';
import type { NoteFormData } from '@/components/notes/NoteForm.vue';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import notesRoute from '@/routes/notes';
import type { NoteDetail, NoteTag } from '@/types/notes';

const props = defineProps<{ note: NoteDetail; allTags: NoteTag[] }>();

const initial: NoteFormData = {
    name: props.note.name,
    link: props.note.link ?? '',
    description: props.note.description ?? '',
    is_public: props.note.is_public,
    is_favorite: props.note.is_favorite,
    tag_ids: props.note.tags.map((t) => t.id),
};
const submit = (form: InertiaForm<NoteFormData>) => form.put(notesRoute.update(props.note.id).url);
</script>

<template>
    <Head :title="`Edit ${note.name}`" />
    <FluidAppLayout width="wide">
        <NoteForm
            :initial="initial"
            :all-tags="allTags"
            :files="note.files"
            heading="Editing"
            :back-href="notesRoute.show(note.id).url"
            :back-label="note.name.length > 28 ? 'Back to note' : note.name"
            submit-label="Save note"
            @submit="submit"
        />
    </FluidAppLayout>
</template>
