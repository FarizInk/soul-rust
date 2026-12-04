// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const create = defineRoute('post', '/api/temp-upload/shortlink');
export const get = defineRoute('get', '/api/temp-upload/shortlink/{code}');

export default { create, get };
