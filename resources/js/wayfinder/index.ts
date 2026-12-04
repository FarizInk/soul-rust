// LARAVEL-RUST-UPGRADE: check whether laravel-rust ships a TypeScript route generator (a Wayfinder
// equivalent). If it does, generate `@/routes` and `@/actions` from the Rust routes and delete this
// hand-written helper plus the modules under resources/js/routes and resources/js/actions.
//
// Same call shapes as the Wayfinder output soul used: `route(args?, options?)` → `{ url, method }`,
// `route.url(args?, options?)` → string, and `route.form(args?, options?)` → `{ action, method }`.
// Routes without parameters take the options as their first argument.
//
// One deliberate difference: `.form()` returns the real HTTP verb instead of `post` plus
// `?_method=PUT`. Inertia sends real PUT/PATCH/DELETE requests, and laravel-rust only spoofs
// methods from a `_method` body field, not from the query string.

export type QueryParams = {
    [key: string]: string | number | boolean | (string | number)[] | null | undefined | QueryParams;
};

export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

export type RouteQueryOptions = {
    query?: QueryParams;
    mergeQuery?: QueryParams;
};

export type RouteDefinition<TMethod extends Method> = { url: string; method: TMethod };

export type RouteFormDefinition<TMethod extends Method> = { action: string; method: TMethod };

type ParamValue = string | number | { id: string | number };
export type RouteArgs = ParamValue | ParamValue[] | Record<string, ParamValue>;

const getValue = (value: string | number | boolean) => {
    if (value === true) return '1';
    if (value === false) return '0';
    return value.toString();
};

const addNestedParams = (obj: QueryParams, prefix: string, params: URLSearchParams) => {
    Object.entries(obj).forEach(([subKey, value]) => {
        if (value === undefined) return;
        const paramKey = `${prefix}[${subKey}]`;
        if (Array.isArray(value)) {
            value.forEach((v) => params.append(`${paramKey}[]`, getValue(v)));
        } else if (value !== null && typeof value === 'object') {
            addNestedParams(value, paramKey, params);
        } else if (value !== null) {
            params.set(paramKey, getValue(value));
        }
    });
};

const clearParamFamily = (params: URLSearchParams, key: string) => {
    [...params.keys()]
        .filter((paramKey) => paramKey === key || paramKey.startsWith(`${key}[`))
        .forEach((paramKey) => params.delete(paramKey));
};

export const queryParams = (options?: RouteQueryOptions): string => {
    if (!options || (!options.query && !options.mergeQuery)) return '';

    const query = options.query ?? options.mergeQuery ?? {};
    const includeExisting = options.mergeQuery !== undefined;
    const params = new URLSearchParams(includeExisting && typeof window !== 'undefined' ? window.location.search : '');

    for (const key in query) {
        const value = query[key];
        if (includeExisting) clearParamFamily(params, key);
        if (value === undefined || value === null) continue;
        if (Array.isArray(value)) {
            value.forEach((v) => params.append(`${key}[]`, v.toString()));
        } else if (typeof value === 'object') {
            addNestedParams(value, key, params);
        } else {
            params.set(key, getValue(value));
        }
    }

    const str = params.toString();
    return str.length > 0 ? `?${str}` : '';
};

const paramValue = (value: ParamValue) => (typeof value === 'object' ? value.id : value).toString();

export const buildUrl = (pattern: string, args?: RouteArgs, options?: RouteQueryOptions): string => {
    const names = [...pattern.matchAll(/\{(\w+)\??\}/g)].map((match) => match[1]);
    const values: Record<string, ParamValue> =
        args === undefined
            ? {}
            : Array.isArray(args)
              ? Object.fromEntries(names.map((name, i) => [name, args[i]]))
              : typeof args === 'object' && !('id' in args && names.length === 1 && !(names[0] in args))
                ? (args as Record<string, ParamValue>)
                : { [names[0]]: args as ParamValue };

    const path = names.reduce((url, name) => {
        const value = values[name];
        if (value === undefined) {
            if (url.includes(`{${name}?}`)) return url.replace(`{${name}?}`, '');
            throw new Error(`Missing route parameter "${name}" for ${pattern}`);
        }
        return url.replace(new RegExp(`\\{${name}\\??\\}`), encodeURIComponent(paramValue(value)));
    }, pattern);

    return (path.replace(/\/+$/, '') || '/') + queryParams(options);
};

type HasParams<P extends string> = P extends `${string}{${string}}${string}` ? true : false;

type ParamRoute<M extends Method> = {
    (args: RouteArgs, options?: RouteQueryOptions): RouteDefinition<M>;
    url: (args: RouteArgs, options?: RouteQueryOptions) => string;
    form: (args: RouteArgs, options?: RouteQueryOptions) => RouteFormDefinition<M>;
    definition: { method: M; url: string };
};

type PlainRoute<M extends Method> = {
    (options?: RouteQueryOptions): RouteDefinition<M>;
    url: (options?: RouteQueryOptions) => string;
    form: (options?: RouteQueryOptions) => RouteFormDefinition<M>;
    definition: { method: M; url: string };
};

export type Route<M extends Method, P extends string> = HasParams<P> extends true ? ParamRoute<M> : PlainRoute<M>;

export function defineRoute<M extends Method, P extends string>(method: M, pattern: P): Route<M, P> {
    const takesParams = /\{\w+\??\}/.test(pattern);
    const url = (first?: RouteArgs | RouteQueryOptions, second?: RouteQueryOptions) =>
        takesParams
            ? buildUrl(pattern, first as RouteArgs, second)
            : buildUrl(pattern, undefined, first as RouteQueryOptions | undefined);

    const route = (first?: RouteArgs | RouteQueryOptions, second?: RouteQueryOptions) => ({
        url: url(first, second),
        method,
    });
    route.url = url;
    route.form = (first?: RouteArgs | RouteQueryOptions, second?: RouteQueryOptions) => ({
        action: url(first, second),
        method,
    });
    route.definition = { method, url: pattern };

    return route as unknown as Route<M, P>;
}
