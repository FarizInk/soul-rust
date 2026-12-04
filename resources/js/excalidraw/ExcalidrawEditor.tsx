import '@excalidraw/excalidraw/index.css';
import { Excalidraw, MainMenu, exportToBlob } from '@excalidraw/excalidraw';
import type { ExcalidrawImperativeAPI } from '@excalidraw/excalidraw/types';
import { router } from '@inertiajs/vue3';
import { useState, useCallback, useEffect, useRef } from 'react';
import { apiFetch } from './api';
import LucideIcon from './LucideIcon';
import './excalidraw-app.css';

export type EditorProps = {
    initialDrawing: {
        id?: string;
        title?: string;
        data?: Record<string, unknown> | null;
        is_public?: boolean;
    } | null;
    /** The app's theme switch (useTheme), so the dock's theme menu stays in sync. */
    onToggleTheme: () => void;
    onOpenPalette: () => void;
};

const isDarkNow = () => document.documentElement.classList.contains('dark');

type SaveStatus = 'idle' | 'saving' | 'saved' | 'error';

export default function ExcalidrawEditor({ initialDrawing, onToggleTheme, onOpenPalette }: EditorProps) {
    const [saveStatus, setSaveStatus] = useState<SaveStatus>('idle');
    const [title, setTitle] = useState(initialDrawing?.title || 'Untitled Drawing');
    const [currentDrawingId, setCurrentDrawingId] = useState<string | null>(initialDrawing?.id || null);
    const [isPublic, setIsPublic] = useState(initialDrawing?.is_public ?? false);
    const [copied, setCopied] = useState(false);
    const [isDark, setIsDark] = useState(isDarkNow);
    const excalidrawAPI = useRef<ExcalidrawImperativeAPI | null>(null);

    // The theme can change from the dock or the palette too: follow <html class="dark">.
    useEffect(() => {
        const observer = new MutationObserver(() => setIsDark(isDarkNow()));
        observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });
        return () => observer.disconnect();
    }, []);

    const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const lastSavedDataRef = useRef<string>('');

    const shareUrl = currentDrawingId ? `${window.location.origin}/excalidraw/s/${currentDrawingId}` : '';

    const handleTogglePublic = useCallback(async () => {
        if (!currentDrawingId) return;
        try {
            const res = await apiFetch(`/api/drawings/${currentDrawingId}/toggle-public`, {
                method: 'PATCH',
            });
            if (!res.ok) throw new Error();
            const updated = await res.json();
            setIsPublic(updated.is_public);
        } catch {
            // silently fail
        }
    }, [currentDrawingId]);

    const handleCopyLink = useCallback(() => {
        void navigator.clipboard.writeText(shareUrl).then(() => {
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        });
    }, [shareUrl]);

    const saveDrawing = useCallback(
        async (force = false) => {
            if (!excalidrawAPI.current) return;

            const elements = excalidrawAPI.current.getSceneElements();
            const appState = excalidrawAPI.current.getAppState();

            const data = {
                type: 'excalidraw',
                version: 2,
                source: 'soul-app',
                elements,
                appState: {
                    viewBackgroundColor: appState.viewBackgroundColor,
                    gridSize: appState.gridSize,
                },
            };

            const serialized = JSON.stringify(data);
            if (!force && serialized === lastSavedDataRef.current) return;
            lastSavedDataRef.current = serialized;

            setSaveStatus('saving');

            try {
                let thumbnail: string | null = null;
                try {
                    const blob = await exportToBlob({
                        elements: elements as any,
                        appState: {
                            ...appState,
                            exportBackground: true,
                            exportWithDarkMode: false,
                        },
                        files: (excalidrawAPI.current as any).getFiles?.() || null,
                        mimeType: 'image/png',
                        quality: 0.7,
                        maxWidthOrHeight: 400,
                    });
                    if (blob) {
                        thumbnail = await new Promise<string>((resolve) => {
                            const reader = new FileReader();
                            reader.onloadend = () => resolve(reader.result as string);
                            reader.readAsDataURL(blob);
                        });
                    }
                } catch {
                    // thumbnail generation is optional
                }

                const payload: Record<string, unknown> = {
                    title,
                    data,
                    ...(thumbnail ? { thumbnail } : {}),
                };

                if (currentDrawingId) {
                    const res = await apiFetch(`/api/drawings/${currentDrawingId}`, {
                        method: 'PUT',
                        body: JSON.stringify(payload),
                    });
                    if (!res.ok) throw new Error('Save failed');
                } else {
                    const res = await apiFetch('/api/drawings', {
                        method: 'POST',
                        body: JSON.stringify(payload),
                    });
                    if (!res.ok) {
                        console.error('[Excalidraw] POST failed:', res.status, await res.text());
                        throw new Error('Save failed');
                    }
                    const created = await res.json();
                    setCurrentDrawingId(created.id);
                    // Through Inertia so back/forward and a reload land on this drawing.
                    router.replace({
                        url: `/excalidraw/${created.id}`,
                        props: (props) => ({ ...props, drawing: created }),
                        preserveState: true,
                        preserveScroll: true,
                    });
                }

                setSaveStatus('saved');
                setTimeout(() => setSaveStatus('idle'), 2000);
            } catch {
                setSaveStatus('error');
                setTimeout(() => setSaveStatus('idle'), 3000);
            }
        },
        [title, currentDrawingId],
    );

    const debouncedSave = useCallback(() => {
        if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
        saveTimerRef.current = setTimeout(() => saveDrawing(), 3000);
    }, [saveDrawing]);

    const handleChange = useCallback(() => {
        debouncedSave();
    }, [debouncedSave]);

    useEffect(() => {
        const handleKeyDown = (e: KeyboardEvent) => {
            if ((e.metaKey || e.ctrlKey) && e.key === 's') {
                e.preventDefault();
                void saveDrawing(true);
            }
        };
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, [saveDrawing]);

    // Leaving the page (dock, palette, back) unmounts the editor: save what the debounce held.
    const saveRef = useRef(saveDrawing);
    saveRef.current = saveDrawing;
    useEffect(() => {
        return () => {
            if (saveTimerRef.current) {
                clearTimeout(saveTimerRef.current);
                void saveRef.current(true);
            }
        };
    }, []);

    return (
        <div className="excalidraw-wrapper">
            <div className="excalidraw-topbar">
                <a
                    href="/excalidraw"
                    className="excalidraw-back-btn"
                    onClick={(e) => {
                        if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
                        e.preventDefault();
                        router.visit('/excalidraw');
                    }}
                >
                    <LucideIcon name="arrow-left" size={18} />
                    <span>Drawings</span>
                </a>
                <input
                    type="text"
                    value={title}
                    onChange={(e) => setTitle(e.target.value)}
                    onBlur={() => saveDrawing(true)}
                    onKeyDown={(e) => {
                        if (e.key === 'Enter') {
                            e.currentTarget.blur();
                        }
                    }}
                    className="excalidraw-title-input"
                    placeholder="Drawing title..."
                />
                <div className="excalidraw-topbar-actions">
                    <button
                        type="button"
                        onClick={handleTogglePublic}
                        disabled={!currentDrawingId}
                        className={`excalidraw-share-toggle ${isPublic ? 'is-public' : 'is-private'}`}
                        title={isPublic ? 'Public — click to make private' : 'Private — click to make public'}
                    >
                        {isPublic ? (
                            <>
                                <LucideIcon name="globe" size={16} /> Public
                            </>
                        ) : (
                            <>
                                <LucideIcon name="lock" size={16} /> Private
                            </>
                        )}
                    </button>
                    {isPublic && currentDrawingId && (
                        <button
                            type="button"
                            onClick={handleCopyLink}
                            className="excalidraw-copy-link-btn"
                            title="Copy share link"
                        >
                            <LucideIcon name={copied ? 'check' : 'copy'} size={16} />
                            {copied ? 'Copied!' : 'Copy Link'}
                        </button>
                    )}
                    <button
                        type="button"
                        onClick={onOpenPalette}
                        className="excalidraw-theme-btn"
                        title="Go to… (Ctrl+K)"
                        aria-label="Open command palette"
                    >
                        <LucideIcon name="search" size={18} />
                    </button>
                    <button
                        type="button"
                        onClick={onToggleTheme}
                        className="excalidraw-theme-btn"
                        title={isDark ? 'Switch to light mode' : 'Switch to dark mode'}
                    >
                        {isDark ? <LucideIcon name="sun" size={18} /> : <LucideIcon name="moon" size={18} />}
                    </button>
                    <button
                        type="button"
                        onClick={() => saveDrawing(true)}
                        disabled={saveStatus === 'saving'}
                        className="excalidraw-save-btn"
                    >
                        {saveStatus === 'saving' ? (
                            <>
                                <LucideIcon name="loader" size={16} className="excalidraw-spin" /> Saving...
                            </>
                        ) : (
                            <>
                                <LucideIcon name="save" size={16} /> Save
                            </>
                        )}
                    </button>
                    <div className="excalidraw-save-status">
                        {saveStatus === 'saved' && (
                            <span className="save-saved">
                                <LucideIcon name="check" size={14} /> Saved
                            </span>
                        )}
                        {saveStatus === 'error' && (
                            <span className="save-error">
                                <LucideIcon name="x" size={14} /> Error
                            </span>
                        )}
                    </div>
                </div>
            </div>
            <div className="excalidraw-container">
                <Excalidraw
                    excalidrawAPI={(api) => {
                        excalidrawAPI.current = api;
                    }}
                    initialData={
                        initialDrawing?.data
                            ? {
                                  elements: (initialDrawing.data as any).elements || [],
                                  appState: (initialDrawing.data as any).appState || {},
                                  scrollToContent: true,
                              }
                            : undefined
                    }
                    onChange={handleChange}
                    gridModeEnabled={false}
                    viewModeEnabled={false}
                    theme={isDark ? 'dark' : 'light'}
                >
                    <MainMenu>
                        <MainMenu.DefaultItems.LoadScene />
                        <MainMenu.DefaultItems.Export />
                        <MainMenu.DefaultItems.ClearCanvas />
                        <MainMenu.DefaultItems.ChangeCanvasBackground />
                    </MainMenu>
                </Excalidraw>
            </div>
        </div>
    );
}
