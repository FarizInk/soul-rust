import '@excalidraw/excalidraw/index.css';
import { Excalidraw } from '@excalidraw/excalidraw';
import React from 'react';
import LucideIcon from './LucideIcon';

type Props = {
    drawing: {
        title?: string;
        data?: Record<string, unknown>;
    };
};

export default function DrawingViewer({ drawing }: Props) {
    return (
        <div className="excalidraw-wrapper">
            <div className="excalidraw-topbar">
                <div className="excalidraw-share-title">
                    <LucideIcon name="pen-tool" size={20} />
                    <span>{drawing.title || 'Untitled Drawing'}</span>
                </div>
                <a href="/excalidraw" className="excalidraw-back-btn">
                    <LucideIcon name="pencil" size={16} />
                    Try Excalidraw
                </a>
            </div>
            <div className="excalidraw-container">
                <Excalidraw
                    initialData={
                        drawing?.data
                            ? {
                                  elements: (drawing.data as any).elements || [],
                                  appState: {
                                      ...(drawing.data as any).appState,
                                      scrollToContent: true,
                                  },
                              }
                            : undefined
                    }
                    viewModeEnabled={true}
                    gridModeEnabled={false}
                    theme={document.documentElement.classList.contains('dark') ? 'dark' : 'light'}
                />
            </div>
        </div>
    );
}
