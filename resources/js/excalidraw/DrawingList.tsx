import React from 'react';
import { useState, useCallback } from 'react';
import { apiFetch } from './api';
import LucideIcon from './LucideIcon';
import { applyTheme } from './theme';

type Drawing = {
    id: number;
    title: string;
    thumbnail: string | null;
    created_at: string;
    updated_at: string;
};

type Props = {
    drawings: Drawing[];
};

export default function DrawingList({ drawings: initialDrawings }: Props) {
    const [drawings, setDrawings] = useState(initialDrawings);
    const [deleteConfirmId, setDeleteConfirmId] = useState<number | null>(null);
    const [search, setSearch] = useState('');
    const [isDark, setIsDark] = useState(document.documentElement.classList.contains('dark'));

    const toggleTheme = useCallback(() => {
        const next = !isDark;
        setIsDark(next);
        applyTheme(next);
    }, [isDark]);

    const filtered = drawings.filter((d) => d.title.toLowerCase().includes(search.toLowerCase()));

    const handleDelete = async (id: number) => {
        try {
            const res = await apiFetch(`/api/drawings/${id}`, {
                method: 'DELETE',
            });
            if (!res.ok) throw new Error();
            setDrawings((prev) => prev.filter((d) => d.id !== id));
            setDeleteConfirmId(null);
        } catch {
            alert('Failed to delete drawing');
        }
    };

    const formatDate = (dateStr: string) => {
        const date = new Date(dateStr);
        return date.toLocaleDateString('en-US', {
            month: 'short',
            day: 'numeric',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
        });
    };

    return (
        <div className="excalidraw-list-page">
            <div className="excalidraw-list-header">
                <div className="excalidraw-list-header-inner">
                    <div className="excalidraw-list-title-row">
                        <h1 className="excalidraw-list-title">Excalidraw</h1>
                        <div className="excalidraw-list-title-actions">
                            <button
                                type="button"
                                onClick={toggleTheme}
                                className="excalidraw-theme-btn"
                                title={isDark ? 'Switch to light mode' : 'Switch to dark mode'}
                            >
                                {isDark ? <LucideIcon name="sun" size={18} /> : <LucideIcon name="moon" size={18} />}
                            </button>
                            <a href="/dashboard" className="excalidraw-back-dashboard">
                                <LucideIcon name="layout-dashboard" size={16} />
                                Dashboard
                            </a>
                        </div>
                    </div>
                    <div className="excalidraw-list-actions">
                        <div className="excalidraw-search-wrapper">
                            <LucideIcon name="search" size={16} className="excalidraw-search-icon" />
                            <input
                                type="text"
                                placeholder="Search drawings..."
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                className="excalidraw-search-input"
                            />
                        </div>
                        <a href="/excalidraw/new" className="excalidraw-new-btn">
                            <LucideIcon name="plus" size={18} />
                            New Drawing
                        </a>
                    </div>
                </div>
            </div>

            <div className="excalidraw-list-content">
                {filtered.length === 0 ? (
                    <div className="excalidraw-empty">
                        <LucideIcon name="pencil" size={48} className="excalidraw-empty-icon" />
                        <p>{search ? 'No drawings match your search' : 'No drawings yet'}</p>
                        {!search && (
                            <a href="/excalidraw/new" className="excalidraw-new-btn">
                                <LucideIcon name="plus" size={18} />
                                Create your first drawing
                            </a>
                        )}
                    </div>
                ) : (
                    <div className="excalidraw-grid">
                        {filtered.map((drawing) => (
                            <div key={drawing.id} className="excalidraw-card">
                                <a href={`/excalidraw/${drawing.id}`} className="excalidraw-card-link">
                                    <div className="excalidraw-card-thumb">
                                        {drawing.thumbnail ? (
                                            <img src={drawing.thumbnail} alt={drawing.title} />
                                        ) : (
                                            <div className="excalidraw-card-placeholder">
                                                <LucideIcon name="pen-tool" size={32} />
                                            </div>
                                        )}
                                    </div>
                                    <div className="excalidraw-card-info">
                                        <h3 className="excalidraw-card-title">{drawing.title}</h3>
                                        <p className="excalidraw-card-date">{formatDate(drawing.updated_at)}</p>
                                    </div>
                                </a>
                                <button
                                    className="excalidraw-card-delete"
                                    onClick={(e) => {
                                        e.preventDefault();
                                        setDeleteConfirmId(drawing.id);
                                    }}
                                    title="Delete drawing"
                                >
                                    <LucideIcon name="trash-2" size={16} />
                                </button>
                            </div>
                        ))}
                    </div>
                )}
            </div>

            {deleteConfirmId && (
                <div className="excalidraw-modal-overlay" onClick={() => setDeleteConfirmId(null)}>
                    <div className="excalidraw-modal" onClick={(e) => e.stopPropagation()}>
                        <h3>Delete Drawing</h3>
                        <p>Are you sure you want to delete this drawing? This cannot be undone.</p>
                        <div className="excalidraw-modal-actions">
                            <button className="excalidraw-btn-secondary" onClick={() => setDeleteConfirmId(null)}>
                                Cancel
                            </button>
                            <button className="excalidraw-btn-danger" onClick={() => handleDelete(deleteConfirmId)}>
                                Delete
                            </button>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
