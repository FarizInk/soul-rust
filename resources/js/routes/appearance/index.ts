// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const edit = defineRoute('get', '/settings/appearance');

export default { edit };
