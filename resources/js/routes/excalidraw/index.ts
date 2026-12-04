// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const share = defineRoute('get', '/excalidraw/s/{drawing}');
export const index = defineRoute('get', '/excalidraw');
export const newMethod = defineRoute('get', '/excalidraw/new');
export const edit = defineRoute('get', '/excalidraw/{drawing}');

export default { share, index, new: newMethod, edit };
