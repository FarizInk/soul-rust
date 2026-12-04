// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/api-keys');
export const store = defineRoute('post', '/api-keys');
export const destroy = defineRoute('delete', '/api-keys/{id}');

export default { index, store, destroy };
