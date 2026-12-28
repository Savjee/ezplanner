import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import { useBasePath } from '../../url';

interface Recipe {
    id: number;
    name: string;
    ingredients: number;
    times_eaten: number;
}

export default function Index({ recipes }: { recipes: Recipe[] }) {
    const base = useBasePath();
    const [search, setSearch] = useState('');
    const needle = search.trim().toLowerCase();
    const shown = recipes.filter((recipe) => recipe.name.toLowerCase().includes(needle));

    return (
        <>
            <Head title="Recepten" />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold">Recepten</h1>
                    <Link href={`${base}/`} className="text-sm opacity-60 hover:opacity-100">
                        ← Terug
                    </Link>
                </header>

                <div className="flex gap-2">
                    <input
                        type="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Zoeken"
                        aria-label="Zoeken"
                        className="min-w-0 flex-1 rounded-sm border border-current bg-transparent px-1.5 py-0.5"
                    />
                    <Link href={`${base}/recipes/create`} className="rounded-sm border border-current px-2 py-0.5">
                        Nieuw recept
                    </Link>
                </div>

                {shown.length === 0 ? (
                    <p className="text-sm opacity-60">
                        {recipes.length === 0 ? 'Nog geen recepten.' : 'Geen recepten gevonden.'}
                    </p>
                ) : (
                    <ul className="flex flex-col">
                        {shown.map((recipe) => (
                            <li key={recipe.id}>
                                <Link
                                    href={`${base}/recipes/${recipe.id}`}
                                    className="flex items-baseline justify-between gap-2 border-b border-neutral-200 py-2 dark:border-neutral-800"
                                >
                                    <span className="break-words">{recipe.name}</span>
                                    <span className="shrink-0 text-sm opacity-60">
                                        {recipe.ingredients} {recipe.ingredients === 1 ? 'ingrediënt' : 'ingrediënten'}{' '}
                                        · {recipe.times_eaten > 0 ? `${recipe.times_eaten}×` : 'nog niet'} gegeten
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </main>
        </>
    );
}
