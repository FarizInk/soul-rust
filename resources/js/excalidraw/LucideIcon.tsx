import React from 'react';

type IconNode = [string, Record<string, string | number>];

const iconData: Record<string, IconNode[]> = {
    'arrow-left': [
        ['path', { d: 'm12 19-7-7 7-7' }],
        ['path', { d: 'M19 12H5' }],
    ],
    'layout-dashboard': [
        ['rect', { width: '7', height: '9', x: '3', y: '3', rx: '1' }],
        ['rect', { width: '7', height: '5', x: '14', y: '3', rx: '1' }],
        ['rect', { width: '7', height: '9', x: '14', y: '12', rx: '1' }],
        ['rect', { width: '7', height: '5', x: '3', y: '16', rx: '1' }],
    ],
    'pen-tool': [
        [
            'path',
            {
                d: 'M15.707 21.293a1 1 0 0 1-1.414 0l-1.586-1.586a1 1 0 0 1 0-1.414l5.586-5.586a1 1 0 0 1 1.414 0l1.586 1.586a1 1 0 0 1 0 1.414z',
            },
        ],
        [
            'path',
            {
                d: 'm18 13-1.375-6.874a1 1 0 0 0-.746-.776L3.235 2.028a1 1 0 0 0-1.207 1.207L5.35 15.879a1 1 0 0 0 .776.746L13 18',
            },
        ],
        ['path', { d: 'm2.3 2.3 7.286 7.286' }],
        ['circle', { cx: '11', cy: '11', r: '2' }],
    ],
    pencil: [
        [
            'path',
            {
                d: 'M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z',
            },
        ],
        ['path', { d: 'm15 5 4 4' }],
    ],
    plus: [
        ['path', { d: 'M5 12h14' }],
        ['path', { d: 'M12 5v14' }],
    ],
    search: [
        ['circle', { cx: '11', cy: '11', r: '8' }],
        ['path', { d: 'm21 21-4.3-4.3' }],
    ],
    'trash-2': [
        ['path', { d: 'M3 6h18' }],
        ['path', { d: 'M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6' }],
        ['path', { d: 'M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2' }],
        ['line', { x1: '10', x2: '10', y1: '11', y2: '17' }],
        ['line', { x1: '14', x2: '14', y1: '11', y2: '17' }],
    ],
    sun: [
        ['circle', { cx: '12', cy: '12', r: '4' }],
        ['path', { d: 'M12 2v2' }],
        ['path', { d: 'M12 20v2' }],
        ['path', { d: 'm4.93 4.93 1.41 1.41' }],
        ['path', { d: 'm17.66 17.66 1.41 1.41' }],
        ['path', { d: 'M2 12h2' }],
        ['path', { d: 'M20 12h2' }],
        ['path', { d: 'm6.34 17.66-1.41 1.41' }],
        ['path', { d: 'm19.07 4.93-1.41 1.41' }],
    ],
    moon: [['path', { d: 'M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z' }]],
    save: [
        [
            'path',
            { d: 'M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z' },
        ],
        ['path', { d: 'M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7' }],
        ['path', { d: 'M7 3v4a1 1 0 0 0 1 1h7' }],
    ],
    check: [['path', { d: 'M20 6 9 17l-5-5' }]],
    loader: [
        ['path', { d: 'M12 2v4' }],
        ['path', { d: 'm16.2 7.8 2.9-2.9' }],
        ['path', { d: 'M18 12h4' }],
        ['path', { d: 'm16.2 16.2 2.9 2.9' }],
        ['path', { d: 'M12 18v4' }],
        ['path', { d: 'm4.9 19.1 2.9-2.9' }],
        ['path', { d: 'M2 12h4' }],
        ['path', { d: 'm4.9 4.9 2.9 2.9' }],
    ],
    x: [
        ['path', { d: 'M18 6 6 18' }],
        ['path', { d: 'm6 6 12 12' }],
    ],
    link: [
        ['path', { d: 'M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71' }],
        ['path', { d: 'M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71' }],
    ],
    globe: [
        ['circle', { cx: '12', cy: '12', r: '10' }],
        ['path', { d: 'M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20' }],
        ['path', { d: 'M2 12h20' }],
    ],
    lock: [
        ['rect', { width: '18', height: '11', x: '3', y: '11', rx: '2', ry: '2' }],
        ['path', { d: 'M7 11V7a5 5 0 0 1 10 0v4' }],
    ],
    copy: [
        ['rect', { width: '14', height: '14', x: '8', y: '8', rx: '2', ry: '2' }],
        ['path', { d: 'M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2' }],
    ],
};

type Props = {
    name: keyof typeof iconData;
    size?: number;
    className?: string;
};

export default function LucideIcon({ name, size = 20, className }: Props) {
    const nodes = iconData[name];
    if (!nodes) return null;

    return (
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
            className={className}
        >
            {nodes.map(([tag, attrs], i) => React.createElement(tag, { ...attrs, key: i }))}
        </svg>
    );
}
