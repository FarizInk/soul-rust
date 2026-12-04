// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const index = defineRoute('get', '/summarizer');
export const summarize = defineRoute('post', '/summarizer/summarize');
export const run = defineRoute('get', '/summarizer/runs/{id}');

export default { index, summarize, run };
