import { Head, Link, router } from '@inertiajs/react';
import { type KeyboardEvent, useEffect, useId, useRef, useState } from 'react';

import { BookIcon } from '../components/BookIcon';
import { useBasePath } from '../url';

interface Day {
    date: string;
    values: Record<string, string>;
}

interface Recipe {
    id: number;
    name: string;
}

interface Suggestion {
    name: string;
    hasRecipe: boolean;
}

interface Props {
    sections: string[];
    days: Day[];
    suggestions: Record<string, string[]>;
    recipes: Recipe[];
    meals_section: string;
}

export default function Planning({ sections, days, suggestions, recipes, meals_section }: Props) {
    const base = useBasePath();

    return (
        <>
            <Head title="EZPlanner" />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold">EZPlanner</h1>
                    <div className="flex items-center gap-1">
                        <Link
                            href={`${base}/recipes`}
                            aria-label="Recepten"
                            className="rounded p-1 opacity-60 hover:opacity-100"
                        >
                            <BookIcon className="size-5" />
                        </Link>
                        <Link
                            href={`${base}/settings`}
                            aria-label="Instellingen"
                            className="rounded p-1 opacity-60 hover:opacity-100"
                        >
                            <svg
                                viewBox="0 0 24 24"
                                className="size-5"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth={2}
                            >
                                <circle cx="12" cy="12" r="3" />
                                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
                            </svg>
                        </Link>
                    </div>
                </header>

                {days.map((day) => (
                    <section key={day.date} className="flex flex-col gap-1">
                        <h2 className="border-b border-current pb-0.5">{formatDay(day.date)}</h2>

                        {sections.map((section) => (
                            <div key={section} className="flex items-center gap-2">
                                <span className="w-20 shrink-0">{section}</span>
                                <Entry
                                    date={day.date}
                                    section={section}
                                    initial={day.values[section] ?? ''}
                                    suggestions={withRecipes(
                                        suggestions[section] ?? [],
                                        recipes,
                                        section === meals_section,
                                    )}
                                    recipes={recipes}
                                />
                            </div>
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
    suggestions: Suggestion[];
    recipes: Recipe[];
}

function Entry({ date, section, initial, suggestions, recipes }: EntryProps) {
    const list = useId();
    const [value, setValue] = useState(initial);
    const [open, setOpen] = useState(false);
    const [active, setActive] = useState(-1);
    const saved = useRef(initial);
    const unsaved = useRef<(() => void) | null>(null);
    const base = useBasePath();

    const options = open ? matching(suggestions, value) : [];
    const recipe = recipeFor(recipes, value);

    useEffect(() => {
        unsaved.current = null;
        if (value === saved.current) return;

        const entry = { date, section, value };
        const timeout = setTimeout(() => {
            saved.current = value;
            router.post(`${base}/planning-items`, entry, {
                async: true,
                preserveScroll: true,
                preserveState: true,
                showProgress: false,
            });
        }, 400);

        return () => {
            clearTimeout(timeout);
            unsaved.current =
                saved.current === value ? null : () => void saveWhileLeaving(`${base}/planning-items`, entry);
        };
    }, [base, date, section, value]);

    // Leaving the page, such as through the recipe link, would otherwise drop what was typed in the last 400 ms...
    useEffect(() => () => unsaved.current?.(), []);

    function type(text: string) {
        setValue(text);
        setOpen(true);
        setActive(-1);
    }

    function choose(suggestion: Suggestion) {
        setValue(suggestion.name);
        close();
    }

    function close() {
        setOpen(false);
        setActive(-1);
    }

    function navigate(event: KeyboardEvent) {
        if (options.length === 0) return;

        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            const next = active + (event.key === 'ArrowDown' ? 1 : -1);
            setActive(next >= options.length ? -1 : next < -1 ? options.length - 1 : next);
        } else if (event.key === 'Enter' && options[active]) {
            event.preventDefault();
            choose(options[active]);
        } else if (event.key === 'Escape') {
            close();
        }
    }

    return (
        <>
            <div className="relative min-w-0 flex-1">
                <input
                    type="text"
                    role="combobox"
                    aria-label={section}
                    aria-autocomplete="list"
                    aria-expanded={options.length > 0}
                    aria-controls={list}
                    aria-activedescendant={options[active] ? `${list}-${active}` : undefined}
                    autoComplete="off"
                    value={value}
                    onChange={(event) => type(event.target.value)}
                    onFocus={() => setOpen(true)}
                    onBlur={close}
                    onKeyDown={navigate}
                    className="w-full border border-neutral-400 bg-transparent px-1"
                />
                {options.length > 0 && (
                    <ul
                        id={list}
                        role="listbox"
                        className="absolute inset-x-0 top-full z-10 border border-neutral-400 bg-white shadow-md dark:bg-black"
                    >
                        {options.map((suggestion, index) => (
                            <li
                                key={suggestion.name}
                                id={`${list}-${index}`}
                                role="option"
                                aria-selected={index === active}
                                onMouseDown={(event) => {
                                    event.preventDefault();
                                    choose(suggestion);
                                }}
                                className={`flex cursor-pointer items-center justify-between gap-2 px-1.5 py-1 hover:bg-neutral-100 dark:hover:bg-neutral-800 ${index === active ? 'bg-neutral-100 dark:bg-neutral-800' : ''}`}
                            >
                                <span className="min-w-0 wrap-anywhere">{suggestion.name}</span>
                                {suggestion.hasRecipe && (
                                    <span className="shrink-0 opacity-50" title="Heeft een recept">
                                        <BookIcon />
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
            <span className="flex w-5 shrink-0 justify-center">
                {recipe && (
                    <Link
                        href={`${base}/recipes/${recipe.id}`}
                        aria-label={`Recept: ${recipe.name}`}
                        className="opacity-60 hover:opacity-100"
                    >
                        <BookIcon />
                    </Link>
                )}
            </span>
        </>
    );
}

/**
 * Save an entry without an Inertia visit, whose redirect back would land on the page being opened instead.
 * `keepalive` lets the request finish even when the browser leaves the planner altogether.
 */
function saveWhileLeaving(url: string, entry: { date: string; section: string; value: string }) {
    return fetch(url, {
        method: 'POST',
        keepalive: true,
        redirect: 'manual',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify(entry),
    }).catch(() => {});
}

/** A section's most used values, marked when they have a recipe. The meals section also suggests the recipes never planned yet. */
function withRecipes(popular: string[], recipes: Recipe[], isMeals: boolean): Suggestion[] {
    const suggestions = popular.map((name) => ({ name, hasRecipe: recipeFor(recipes, name) !== undefined }));
    if (!isMeals) return suggestions;

    const known = new Set(popular.map(key));

    return suggestions.concat(
        recipes.filter((recipe) => !known.has(key(recipe.name))).map(({ name }) => ({ name, hasRecipe: true })),
    );
}

function recipeFor(recipes: Recipe[], entry: string): Recipe | undefined {
    return recipes.find((recipe) => key(recipe.name) === key(entry));
}

function key(name: string): string {
    return name.trim().toLowerCase();
}

/** The suggestions containing the typed text, once enough is typed, leaving out an exact match... */
function matching(suggestions: Suggestion[], typed: string): Suggestion[] {
    const needle = key(typed);
    if (needle.length < MIN_TYPED) return [];

    return suggestions
        .filter((suggestion) => {
            const candidate = key(suggestion.name);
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
