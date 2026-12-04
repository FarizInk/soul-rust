export interface NoteTag {
    id: string;
    tag?: string;
    name: string;
    color: string | null;
}

export interface NoteFile {
    id: string;
    original_name: string;
    filename?: string;
    mime_type: string;
    size: number;
    presigned_url: string | null;
}

export interface NoteSummary {
    id: string;
    name: string;
    link: string | null;
    description: string | null;
    is_public: boolean;
    is_favorite: boolean;
    is_pinned: boolean;
    created_at: string;
    updated_at: string;
    tags: NoteTag[];
}

export interface NoteDetail extends NoteSummary {
    link_summarize: string | null;
    files: NoteFile[];
}

export interface NoteFilters {
    search: string;
    is_public: string | null;
    is_favorite: string | null;
    tag: string | null;
    sort_by: string;
    sort_order: string;
}

export type SummarizeStatus = 'idle' | 'pending' | 'done' | 'failed' | null;
