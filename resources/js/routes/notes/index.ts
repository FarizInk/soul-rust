// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/notes');
export const store = defineRoute('post', '/notes');
export const create = defineRoute('get', '/notes/create');
export const show = defineRoute('get', '/notes/{note}');
export const update = defineRoute('put', '/notes/{note}');
export const togglePin = defineRoute('patch', '/notes/{note}/toggle-pin');
export const summarize = defineRoute('post', '/notes/{note}/summarize');
export const destroy = defineRoute('delete', '/notes/{note}');
export const edit = defineRoute('get', '/notes/{note}/edit');

export default { index, store, create, show, update, togglePin, summarize, destroy, edit };
