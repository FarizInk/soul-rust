// Hand-written; see resources/js/wayfinder/index.ts. Paths mirror the Rust routes (spec §4).
import { defineRoute } from '@/wayfinder';

export const home = defineRoute('get', '/');
export const dashboard = defineRoute('get', '/dashboard');
export const search = defineRoute('get', '/search');
export const spotify = defineRoute('get', '/spotify');
export const login = defineRoute('get', '/login');
export const logout = defineRoute('post', '/logout');
