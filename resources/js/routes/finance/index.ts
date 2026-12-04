// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/finance');
export const store = defineRoute('post', '/finance');
export const create = defineRoute('get', '/finance/create');
export const show = defineRoute('get', '/finance/{transaction}');
export const update = defineRoute('put', '/finance/{transaction}');
export const destroy = defineRoute('delete', '/finance/{transaction}');
export const edit = defineRoute('get', '/finance/{transaction}/edit');

export default { index, store, create, show, update, destroy, edit };
