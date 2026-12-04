// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const edit = defineRoute('get', '/settings/profile');
export const update = defineRoute('patch', '/settings/profile');
export const destroy = defineRoute('delete', '/settings/profile');

export default { edit, update, destroy };
