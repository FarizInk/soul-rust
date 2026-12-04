// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/backups');
export const list = defineRoute('get', '/backups/list');
export const store = defineRoute('post', '/backups');
export const settings = defineRoute('post', '/backups/settings');
export const download = defineRoute('get', '/backups/{backup}/download');
export const restore = defineRoute('post', '/backups/{backup}/restore');
export const destroy = defineRoute('delete', '/backups/{backup}');

export default { index, list, store, settings, download, restore, destroy };
