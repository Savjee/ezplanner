import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useId, useRef, useState } from 'react';

import { useBasePath } from '../url';

interface Day {
    date: string;
    values: Record<string, string>;
}

interface Props {
    sections: string[];
    days: Day[];
    suggestions: Record<string, string[]>;
}

export default function Planning({ sections, days, suggestions }: Props) {
    const base = useBasePath();

    return (
        <>
            <Head title="EZPlanner" />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold">EZPlanner</h1>
                    <Link
                        href={`${base}/settings`}
                        aria-label="Instellingen"
                        className="rounded p-1 opacity-60 hover:opacity-100"
                    >
                        <svg viewBox="0 0 24 24" className="size-5" fill="none" stroke="currentColor" strokeWidth={2}>
                            <circle cx="12" cy="12" r="3" />
                            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
                        </svg>
                    </Link>
                </header>

                {days.map((day) => (
                    <section key={day.date} className="flex flex-col gap-1">
                        <h2 className="border-b border-current pb-0.5">{formatDay(day.date)}</h2>

                        {sections.map((section) => (
                            <label key={section} className="flex items-center gap-2">
                                <span className="w-20 shrink-0">{section}</span>
                                <Entry
                                    date={day.date}
                                    section={section}
                                    initial={day.values[section] ?? ''}
                                    suggestions={suggestions[section] ?? []}
                                />
                            </label>
                        ))}
                    </section>
                ))}
            </main>
        </>
    );
}

const MAX_SUGGESTIONS = 5;
const MIN_TYPED = 2;

interface EntryProps {
    date: string;
    section: string;
    initial: string;
    suggestions: string[];
}

function Entry({ date, section, initial, suggestions }: EntryProps) {
    const list = useId();
    const [value, setValue] = useState(initial);
    const saved = useRef(initial);
    const base = useBasePath();

    useEffect(() => {
        if (value === saved.current) return;

        const timeout = setTimeout(() => {
            saved.current = value;
            router.post(
                `${base}/planning-items`,
                { date, section, value },
                { async: true, preserveScroll: true, preserveState: true, showProgress: false },
            );
        }, 400);

        return () => clearTimeout(timeout);
    }, [base, date, section, value]);

    return (
        <>
            <input
                type="text"
                list={list}
                autoComplete="off"
                value={value}
                onChange={(event) => setValue(event.target.value)}
                className="min-w-0 flex-1 border border-neutral-400 bg-transparent px-1"
            />
            <datalist id={list}>
                {matching(suggestions, value).map((suggestion) => (
                    <option key={suggestion} value={suggestion} />
                ))}
            </datalist>
        </>
    );
}

/** The most used suggestions containing the typed text, once enough is typed, leaving out an exact match... */
function matching(suggestions: string[], typed: string): string[] {
    const needle = typed.trim().toLowerCase();
    if (needle.length < MIN_TYPED) return [];

    return suggestions
        .filter((suggestion) => {
            const candidate = suggestion.toLowerCase();
            return candidate.includes(needle) && candidate !== needle;
        })
        .slice(0, MAX_SUGGESTIONS);
}

function formatDay(date: string): string {
    const formatted = new Date(`${date}T00:00:00`).toLocaleDateString('nl-BE', {
        weekday: 'long',
        day: 'numeric',
        month: 'long',
    });

    return formatted.charAt(0).toUpperCase() + formatted.slice(1);
}
