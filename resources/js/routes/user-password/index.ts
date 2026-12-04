// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const edit = defineRoute('get', '/settings/password');
export const update = defineRoute('put', '/settings/password');

export default { edit, update };
