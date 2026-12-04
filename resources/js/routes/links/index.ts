// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/links');
export const store = defineRoute('post', '/links');
export const update = defineRoute('put', '/links/{shortLink}');
export const toggle = defineRoute('patch', '/links/{shortLink}/toggle');
export const destroy = defineRoute('delete', '/links/{shortLink}');

export default { index, store, update, toggle, destroy };
