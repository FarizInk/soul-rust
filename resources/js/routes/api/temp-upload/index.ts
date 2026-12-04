// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';
import shortlink from './shortlink';

export const upload = defineRoute('post', '/api/temp-upload/upload');
export { shortlink };

export default { upload, shortlink };
