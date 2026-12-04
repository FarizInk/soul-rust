import { createElement } from 'react';
import { createRoot } from 'react-dom/client';
import type { EditorProps } from './ExcalidrawEditor';
import ExcalidrawEditor from './ExcalidrawEditor';

/** Renders the React editor into a Vue page's element; returns the unmount. */
export function mountEditor(element: HTMLElement, props: EditorProps): () => void {
    const root = createRoot(element);
    root.render(createElement(ExcalidrawEditor, props));
    return () => root.unmount();
}
