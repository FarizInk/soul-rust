function getCookie(name: string): string | null {
    const match = document.cookie.match(new RegExp('(^| )' + name + '=([^;]+)'));
    return match ? decodeURIComponent(match[2]) : null;
}

export async function apiFetch(url: string, options: RequestInit = {}) {
    const xsrfToken = getCookie('XSRF-TOKEN');
    const headers: Record<string, string> = {
        'Content-Type': 'application/json',
        Accept: 'application/json',
        ...(options.headers as Record<string, string> | undefined),
    };

    if (xsrfToken) {
        headers['X-XSRF-TOKEN'] = xsrfToken;
    }

    return fetch(url, {
        ...options,
        headers,
        credentials: 'same-origin',
    });
}
