<script setup lang="ts">
import {
    Bold,
    Italic,
    Strikethrough,
    Code,
    Heading1,
    Heading2,
    Heading3,
    List,
    ListOrdered,
    Quote,
    Link as LinkIcon,
    Undo2,
    Redo2,
} from '@lucide/vue';
import type { Level } from '@tiptap/extension-heading';
import Link from '@tiptap/extension-link';
import Placeholder from '@tiptap/extension-placeholder';
import StarterKit from '@tiptap/starter-kit';
import type { Editor } from '@tiptap/core';
import { useEditor, EditorContent } from '@tiptap/vue-3';
import { ref, reactive, watch, onBeforeUnmount } from 'vue';

const props = withDefaults(
    defineProps<{
        modelValue?: string;
        placeholder?: string;
        disabled?: boolean;
    }>(),
    {
        modelValue: '',
        placeholder: 'Write something...',
        disabled: false,
    },
);

const emit = defineEmits<{
    'update:modelValue': [value: string];
}>();

// Reactive toolbar state — updated from editor events (Vue doesn't re-render on PM transactions).
const active = reactive({
    bold: false,
    italic: false,
    strike: false,
    code: false,
    h1: false,
    h2: false,
    h3: false,
    bulletList: false,
    orderedList: false,
    blockquote: false,
    link: false,
});
const history = reactive({ canUndo: false, canRedo: false });

function syncState(e: Editor) {
    active.bold = e.isActive('bold');
    active.italic = e.isActive('italic');
    active.strike = e.isActive('strike');
    active.code = e.isActive('code');
    active.h1 = e.isActive('heading', { level: 1 });
    active.h2 = e.isActive('heading', { level: 2 });
    active.h3 = e.isActive('heading', { level: 3 });
    active.bulletList = e.isActive('bulletList');
    active.orderedList = e.isActive('orderedList');
    active.blockquote = e.isActive('blockquote');
    active.link = e.isActive('link');
    history.canUndo = e.can().undo();
    history.canRedo = e.can().redo();
}

// Guards so external modelValue writes don't echo back through onUpdate.
let isExternalUpdate = false;

const editor = useEditor({
    content: props.modelValue || '',
    editable: !props.disabled,
    extensions: [
        StarterKit.configure({ heading: { levels: [1, 2, 3] }, link: false }),
        Link.configure({
            openOnClick: false,
            HTMLAttributes: {
                class: 'text-primary underline decoration-s-lime/40 hover:opacity-80 transition-opacity',
            },
        }),
        Placeholder.configure({ placeholder: props.placeholder }),
    ],
    editorProps: {
        attributes: {
            class: 'tiptap-content prose max-w-none focus:outline-none min-h-[130px] px-4 py-3 text-foreground',
        },
    },
    onUpdate: ({ editor }) => {
        syncState(editor);
        if (!isExternalUpdate) {
            emit('update:modelValue', editor.getHTML());
        }
    },
    onSelectionUpdate: ({ editor }) => syncState(editor),
    onTransaction: ({ editor }) => syncState(editor),
});

// External → editor sync (form.reset(), initial load, etc.)
watch(
    () => props.modelValue,
    (val) => {
        const e = editor.value;
        if (!e || e.isDestroyed) return;
        const next = val ?? '';
        if (next === e.getHTML()) return;
        isExternalUpdate = true;
        e.commands.setContent(next, { emitUpdate: false });
        setTimeout(() => {
            isExternalUpdate = false;
        }, 0);
    },
);

watch(
    () => props.disabled,
    (val) => editor.value?.setEditable(!val),
);

onBeforeUnmount(() => editor.value?.destroy());

// Formatting commands
const run = (fn: (chain: ReturnType<Editor['chain']>) => void) => {
    const e = editor.value;
    if (!e) return;
    fn(e.chain().focus());
};
const toggleBold = () => run((c) => c.toggleBold().run());
const toggleItalic = () => run((c) => c.toggleItalic().run());
const toggleStrike = () => run((c) => c.toggleStrike().run());
const toggleCode = () => run((c) => c.toggleCode().run());
const setHeading = (level: Level) => run((c) => c.toggleHeading({ level }).run());
const toggleBulletList = () => run((c) => c.toggleBulletList().run());
const toggleOrderedList = () => run((c) => c.toggleOrderedList().run());
const toggleBlockquote = () => run((c) => c.toggleBlockquote().run());
const undo = () => editor.value?.chain().focus().undo().run();
const redo = () => editor.value?.chain().focus().redo().run();

function toggleLink() {
    const e = editor.value;
    if (!e) return;
    if (e.isActive('link')) {
        e.chain().focus().unsetLink().run();
        return;
    }
    const url = window.prompt('Enter URL:');
    if (url) {
        e.chain().focus().extendMarkRange('link').setLink({ href: url }).run();
    }
}

// Toolbar button class helper
const btnBase = 'p-2 rounded-lg border transition-colors duration-150 disabled:opacity-40 disabled:cursor-not-allowed';

// Resize handle
const containerRef = ref<HTMLElement>();
let resizing = false;
let startY = 0;
let startH = 0;

function onResizeMove(e: MouseEvent | TouchEvent) {
    if (!resizing || !containerRef.value) return;
    const clientY = e instanceof MouseEvent ? e.clientY : (e.touches[0]?.clientY ?? 0);
    const next = Math.max(130, startH + (clientY - startY));
    containerRef.value.style.height = `${next}px`;
}
function onResizeEnd() {
    resizing = false;
    document.removeEventListener('mousemove', onResizeMove);
    document.removeEventListener('mouseup', onResizeEnd);
    document.removeEventListener('touchmove', onResizeMove);
    document.removeEventListener('touchend', onResizeEnd);
}
function startResize(e: MouseEvent | TouchEvent) {
    e.preventDefault();
    if (!containerRef.value) return;
    resizing = true;
    startY = e instanceof MouseEvent ? e.clientY : (e.touches[0]?.clientY ?? 0);
    startH = containerRef.value.offsetHeight;
    document.addEventListener('mousemove', onResizeMove);
    document.addEventListener('mouseup', onResizeEnd);
    document.addEventListener('touchmove', onResizeMove, { passive: false });
    document.addEventListener('touchend', onResizeEnd);
}
</script>

<template>
    <div
        class="border-border bg-popover overflow-hidden rounded-xl transition-all focus-within:border-primary/40 focus-within:ring-2 focus-within:ring-primary/10"
    >
        <!-- Toolbar -->
        <div class="border-border flex flex-wrap gap-1 border-b p-2">
            <button
                type="button"
                :disabled="disabled || !history.canUndo"
                :class="[btnBase, 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent']"
                title="Undo"
                aria-label="Undo"
                @click="undo"
            >
                <Undo2 :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled || !history.canRedo"
                :class="[btnBase, 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent']"
                title="Redo"
                aria-label="Redo"
                @click="redo"
            >
                <Redo2 :size="16" />
            </button>

            <div class="bg-muted mx-1 w-px"></div>

            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.bold
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Bold"
                aria-label="Bold"
                :aria-pressed="active.bold"
                @click="toggleBold"
            >
                <Bold :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.italic
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Italic"
                aria-label="Italic"
                :aria-pressed="active.italic"
                @click="toggleItalic"
            >
                <Italic :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.strike
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Strikethrough"
                aria-label="Strikethrough"
                :aria-pressed="active.strike"
                @click="toggleStrike"
            >
                <Strikethrough :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.code
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Inline code"
                aria-label="Inline code"
                :aria-pressed="active.code"
                @click="toggleCode"
            >
                <Code :size="16" />
            </button>

            <div class="bg-muted mx-1 w-px"></div>

            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.h1
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Heading 1"
                aria-label="Heading 1"
                :aria-pressed="active.h1"
                @click="setHeading(1)"
            >
                <Heading1 :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.h2
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Heading 2"
                aria-label="Heading 2"
                :aria-pressed="active.h2"
                @click="setHeading(2)"
            >
                <Heading2 :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.h3
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Heading 3"
                aria-label="Heading 3"
                :aria-pressed="active.h3"
                @click="setHeading(3)"
            >
                <Heading3 :size="16" />
            </button>

            <div class="bg-muted mx-1 w-px"></div>

            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.bulletList
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Bullet list"
                aria-label="Bullet list"
                :aria-pressed="active.bulletList"
                @click="toggleBulletList"
            >
                <List :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.orderedList
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Numbered list"
                aria-label="Numbered list"
                :aria-pressed="active.orderedList"
                @click="toggleOrderedList"
            >
                <ListOrdered :size="16" />
            </button>
            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.blockquote
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                title="Quote"
                aria-label="Quote"
                :aria-pressed="active.blockquote"
                @click="toggleBlockquote"
            >
                <Quote :size="16" />
            </button>

            <div class="bg-muted mx-1 w-px"></div>

            <button
                type="button"
                :disabled="disabled"
                :class="[
                    btnBase,
                    active.link
                        ? 'text-foreground border-primary/20 bg-primary/15'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground border-transparent',
                ]"
                :title="active.link ? 'Remove link' : 'Add link'"
                :aria-label="active.link ? 'Remove link' : 'Add link'"
                :aria-pressed="active.link"
                @click="toggleLink"
            >
                <LinkIcon :size="16" />
            </button>
        </div>

        <!-- Editor surface -->
        <div ref="containerRef" class="relative" style="min-height: 130px; overflow: hidden">
            <EditorContent :editor="editor" />
            <button
                v-if="!disabled"
                type="button"
                aria-label="Drag to resize editor"
                class="group absolute inset-x-0 bottom-0 h-1.5 cursor-ns-resize bg-transparent p-0 transition-colors hover:from-s-lime/40 hover:to-s-lime/20"
                @mousedown="startResize"
                @touchstart="startResize"
            >
                <span
                    class="bg-muted absolute top-1/2 left-1/2 h-1 w-8 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-opacity group-hover:opacity-100"
                ></span>
            </button>
        </div>
    </div>
</template>

<style scoped>
/* The ProseMirror surface lives inside EditorContent — reach in with :deep(). */
:deep(.ProseMirror) {
    min-height: 130px;
    outline: none;
}

:deep(.ProseMirror p.is-editor-empty:first-child::before) {
    color: var(--color-subdued);
    content: attr(data-placeholder);
    float: left;
    height: 0;
    pointer-events: none;
}

:deep(.ProseMirror h1) {
    font-size: 1.5rem;
    font-weight: 700;
    margin: 0.6em 0 0.4em;
}
:deep(.ProseMirror h2) {
    font-size: 1.25rem;
    font-weight: 700;
    margin: 0.6em 0 0.4em;
}
:deep(.ProseMirror h3) {
    font-size: 1.1rem;
    font-weight: 600;
    margin: 0.5em 0 0.3em;
}
:deep(.ProseMirror blockquote) {
    border-left: 3px solid var(--color-s-lime);
    padding-left: 0.9rem;
    color: var(--color-themed-tertiary);
    font-style: italic;
}
:deep(.ProseMirror code) {
    background-color: var(--color-themed-hover);
    border-radius: 0.25rem;
    padding: 0.1rem 0.35rem;
    font-size: 0.85em;
    font-family: ui-monospace, monospace;
}
:deep(.ProseMirror pre) {
    background-color: var(--color-themed-hover);
    border-radius: 0.5rem;
    padding: 0.75rem 1rem;
    overflow-x: auto;
}
:deep(.ProseMirror pre code) {
    background: transparent;
    padding: 0;
}
:deep(.ProseMirror ul),
:deep(.ProseMirror ol) {
    padding-left: 1.4rem;
}
:deep(.ProseMirror ul) {
    list-style: disc;
}
:deep(.ProseMirror ol) {
    list-style: decimal;
}
</style>
