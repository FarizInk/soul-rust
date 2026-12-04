import React from 'react';
import { createRoot } from 'react-dom/client';
import '@fontsource-variable/space-grotesk';
import '@fontsource/ibm-plex-mono/400.css';
import '../css/fariz-tokens.css';
import './excalidraw/theme-vars.css';
import './excalidraw/excalidraw-app.css';

if (document.getElementById('excalidraw-share')) {
    const { default: DrawingViewer } = await import('./excalidraw/DrawingViewer');
    const container = document.getElementById('excalidraw-share');
    const drawingData = JSON.parse(container!.dataset.drawing!);
    const root = createRoot(container!);
    root.render(React.createElement(DrawingViewer, { drawing: drawingData }));
}
