// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/tags');
export const store = defineRoute('post', '/tags');
export const create = defineRoute('get', '/tags/create');
export const show = defineRoute('get', '/tags/{tag}');
export const update = defineRoute('put', '/tags/{tag}');
export const destroy = defineRoute('delete', '/tags/{tag}');
export const edit = defineRoute('get', '/tags/{tag}/edit');

export default { index, store, create, show, update, destroy, edit };
