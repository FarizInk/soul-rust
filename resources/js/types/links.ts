export interface ShortLink {
    id: string;
    slug: string;
    title: string | null;
    destination_url: string;
    short_url: string;
    is_active: boolean;
    expires_at: string | null;
    clicks_count: number;
    last_clicked_at: string | null;
    created_at: string;
}

export type StatsRange = '7d' | '30d' | '90d' | 'all';

export interface RankedItem {
    label: string;
    count: number;
}

export interface ShortLinkStats {
    range: StatsRange;
    timezone: string;
    totals: { clicks: number; unique_visitors: number; bot_clicks: number };
    daily: Array<{ date: string; clicks: number }>;
    referrers: RankedItem[];
    countries: RankedItem[];
    devices: RankedItem[];
    browsers: RankedItem[];
    os: RankedItem[];
}

export type LinkState = 'live' | 'off' | 'expired';

export function linkState(link: Pick<ShortLink, 'is_active' | 'expires_at'>): LinkState {
    if (!link.is_active) return 'off';
    if (link.expires_at && new Date(link.expires_at).getTime() <= Date.now()) return 'expired';
    return 'live';
}

/** "https://www.example.com/a/b?c" → "example.com/a/b" */
export function prettyDestination(url: string): string {
    try {
        const u = new URL(url);
        const path = u.pathname === '/' ? '' : u.pathname;
        return u.hostname.replace(/^www\./, '') + path;
    } catch {
        return url;
    }
}
