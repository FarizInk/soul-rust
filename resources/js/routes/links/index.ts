// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/links');
export const store = defineRoute('post', '/links');
export const update = defineRoute('put', '/links/{short_link}');
export const toggle = defineRoute('patch', '/links/{short_link}/toggle');
export const destroy = defineRoute('delete', '/links/{short_link}');

export default { index, store, update, toggle, destroy };
