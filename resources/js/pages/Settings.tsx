import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { BookIcon } from '../components/BookIcon';
import { useBasePath } from '../url';

interface PopularMeal {
    name: string;
    times: number;
    recipe_id: number | null;
}

interface McpToken {
    id: number;
    name: string;
    last_used_at: string | null;
    created_at: string;
}

interface Props {
    popular_meals: PopularMeal[];
    mcp_tokens: McpToken[];
    mcp_url: string;
}

const dateTime = new Intl.DateTimeFormat('nl-BE', { dateStyle: 'medium', timeStyle: 'short' });

export default function Settings({ popular_meals, mcp_tokens, mcp_url }: Props) {
    const base = useBasePath();
    const most = popular_meals[0]?.times ?? 1;

    return (
        <>
            <Head title="Instellingen" />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold">Instellingen</h1>
                    <Link href={`${base}/`} className="text-sm opacity-60 hover:opacity-100">
                        ← Terug
                    </Link>
                </header>

                <section className="flex flex-col gap-2">
                    <h2 className="border-b border-current pb-0.5">Populairste gerechten</h2>

                    {popular_meals.length === 0 ? (
                        <p className="text-sm opacity-60">Nog geen gerechten ingevuld.</p>
                    ) : (
                        <ol className="flex flex-col gap-1.5">
                            {popular_meals.map((meal, index) => (
                                <li key={meal.name} className="flex items-center gap-2">
                                    <span className="w-5 shrink-0 text-right tabular-nums opacity-60">
                                        {index + 1}.
                                    </span>
                                    <div className="relative flex-1 px-1.5 py-0.5">
                                        <div
                                            className="absolute inset-y-0 left-0 rounded-sm bg-neutral-200 dark:bg-neutral-800"
                                            style={{ width: `${(meal.times / most) * 100}%` }}
                                        />
                                        {meal.recipe_id === null ? (
                                            <span className="relative">{meal.name}</span>
                                        ) : (
                                            <Link
                                                href={`${base}/recipes/${meal.recipe_id}`}
                                                className="relative flex items-center gap-1.5"
                                            >
                                                <span className="underline decoration-neutral-400 underline-offset-2">
                                                    {meal.name}
                                                </span>
                                                <span className="opacity-60">
                                                    <BookIcon />
                                                </span>
                                            </Link>
                                        )}
                                    </div>
                                    <span className="w-16 shrink-0 text-right">
                                        {meal.recipe_id === null && (
                                            <Link
                                                href={`${base}/recipes/create?name=${encodeURIComponent(meal.name)}`}
                                                className="text-sm opacity-60 hover:opacity-100"
                                            >
                                                + recept
                                            </Link>
                                        )}
                                    </span>
                                    <span className="w-10 shrink-0 text-right tabular-nums">{meal.times}×</span>
                                </li>
                            ))}
                        </ol>
                    )}
                </section>

                <McpTokens tokens={mcp_tokens} url={mcp_url} />
            </main>
        </>
    );
}

function McpTokens({ tokens, url }: { tokens: McpToken[]; url: string }) {
    const base = useBasePath();
    const form = useForm({ name: '' });
    // The token comes once, as flash data, so it stays in state until it is dismissed rather than vanishing on the next visit.
    const { flash } = usePage();
    const [created, setCreated] = useState(() => (typeof flash.mcp_token === 'string' ? flash.mcp_token : null));
    const createdBox = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (created) {
            createdBox.current?.scrollIntoView({ behavior: 'smooth', block: 'center' });
        }
    }, [created]);

    function create(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/settings/mcp-tokens`, {
            preserveScroll: true,
            onSuccess: (page) => {
                const token = page.flash.mcp_token;
                setCreated(typeof token === 'string' ? token : null);
                form.reset();
            },
        });
    }

    function revoke(token: McpToken) {
        if (confirm(`Token "${token.name}" intrekken? Die agent kan dan niet meer aan de planning.`)) {
            router.delete(`${base}/settings/mcp-tokens/${token.id}`, { preserveScroll: true, preserveState: true });
        }
    }

    return (
        <section className="flex flex-col gap-3">
            <h2 className="border-b border-current pb-0.5">MCP-tokens</h2>

            <p className="text-sm opacity-60">
                Agents lezen en vullen de planning via <code className="break-all">{url}</code>, met een token als
                bearer token.
            </p>

            {tokens.length === 0 ? (
                <p className="text-sm opacity-60">Nog geen tokens.</p>
            ) : (
                <ul className="flex flex-col gap-1.5">
                    {tokens.map((token) => (
                        <li key={token.id} className="flex items-center gap-2">
                            <div className="flex min-w-0 flex-1 flex-col">
                                <span className="break-words">{token.name}</span>
                                <span className="text-xs opacity-60">
                                    Aangemaakt {dateTime.format(new Date(token.created_at))} ·{' '}
                                    {token.last_used_at
                                        ? `laatst gebruikt ${dateTime.format(new Date(token.last_used_at))}`
                                        : 'nog niet gebruikt'}
                                </span>
                            </div>
                            <button
                                type="button"
                                onClick={() => revoke(token)}
                                className="shrink-0 text-sm text-red-600 opacity-80 hover:opacity-100"
                            >
                                Intrekken
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            {created ? (
                <div ref={createdBox} className="flex flex-col gap-2 rounded-sm border border-current p-2">
                    <p className="text-sm font-semibold">Kopieer dit token nu: je ziet het maar één keer.</p>
                    <Copyable value={created} />
                    <p className="text-sm opacity-60">In Claude Code bijvoorbeeld:</p>
                    <Copyable
                        value={`claude mcp add --transport http ezplanner ${url} --header "Authorization: Bearer ${created}"`}
                    />
                    <button
                        type="button"
                        onClick={() => setCreated(null)}
                        className="self-end rounded-sm border border-current px-2 py-0.5 text-sm"
                    >
                        Klaar, gekopieerd
                    </button>
                </div>
            ) : (
                <form onSubmit={create} className="flex flex-col gap-1">
                    <div className="flex gap-2">
                        <input
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            placeholder="Naam, zoals Claude op de Mac"
                            maxLength={100}
                            className="flex-1 rounded-sm border border-current bg-transparent px-1.5 py-0.5"
                        />
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-sm border border-current px-2 py-0.5 disabled:opacity-50"
                        >
                            Token aanmaken
                        </button>
                    </div>
                    {form.errors.name && <p className="text-sm text-red-600">{form.errors.name}</p>}
                </form>
            )}
        </section>
    );
}

/** A value to copy. Browsers only offer the clipboard over HTTPS, so the text is also selectable on a tap. */
function Copyable({ value }: { value: string }) {
    return (
        <div className="flex gap-2">
            <input
                readOnly
                value={value}
                onFocus={(event) => event.target.select()}
                className="min-w-0 flex-1 rounded-sm bg-neutral-200 px-1.5 py-0.5 font-mono text-xs dark:bg-neutral-800"
            />
            {typeof window !== 'undefined' && window.isSecureContext && (
                <button
                    type="button"
                    onClick={() => navigator.clipboard.writeText(value)}
                    className="text-sm opacity-60 hover:opacity-100"
                >
                    Kopieer
                </button>
            )}
        </div>
    );
}
