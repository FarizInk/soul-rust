// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const callback = defineRoute('get', '/spotify/callback');
export const generate = defineRoute('post', '/spotify/generate');

export default { callback, generate };
