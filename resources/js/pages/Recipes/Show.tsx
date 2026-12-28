import { Head, Link } from '@inertiajs/react';

import { BackLink } from '../../components/BackLink';
import { useBasePath } from '../../url';

interface Recipe {
    id: number;
    name: string;
    ingredients: string[];
    steps: string | null;
}

interface Eaten {
    times: number;
    last_on: string;
}

const day = new Intl.DateTimeFormat('nl-BE', { day: 'numeric', month: 'long', year: 'numeric' });

export default function Show({ recipe, eaten }: { recipe: Recipe; eaten: Eaten | null }) {
    const base = useBasePath();

    return (
        <>
            <Head title={recipe.name} />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex flex-col gap-1">
                    <BackLink href={`${base}/recipes`}>Recepten</BackLink>
                    <div className="flex items-start justify-between gap-2">
                        <h1 className="min-w-0 text-2xl font-bold wrap-anywhere">{recipe.name}</h1>
                        <Link
                            href={`${base}/recipes/${recipe.id}/edit`}
                            className="mt-1 shrink-0 rounded-sm border border-current px-2 py-0.5 text-sm"
                        >
                            Bewerken
                        </Link>
                    </div>
                    <p className="text-sm opacity-60">
                        {eaten
                            ? `${eaten.times}× gegeten · laatst op ${day.format(new Date(`${eaten.last_on}T00:00:00`))}`
                            : 'Nog niet gegeten'}
                    </p>
                </header>

                <section className="flex flex-col gap-2">
                    <h2 className="border-b border-current pb-0.5">Ingrediënten</h2>
                    {recipe.ingredients.length === 0 ? (
                        <p className="text-sm opacity-60">Nog geen ingrediënten.</p>
                    ) : (
                        <ul className="flex flex-col gap-1">
                            {recipe.ingredients.map((ingredient, index) => (
                                <li key={index} className="flex gap-2">
                                    <span className="opacity-40">–</span>
                                    <span className="min-w-0 wrap-anywhere">{ingredient}</span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <section className="flex flex-col gap-2">
                    <h2 className="border-b border-current pb-0.5">Bereiding</h2>
                    {recipe.steps ? (
                        <p className="whitespace-pre-line wrap-anywhere">{recipe.steps}</p>
                    ) : (
                        <p className="text-sm opacity-60">Nog geen bereiding.</p>
                    )}
                </section>
            </main>
        </>
    );
}
