import { Head, Link } from '@inertiajs/react';

import { useBasePath } from '../url';

interface PopularMeal {
    name: string;
    times: number;
}

interface Props {
    popular_meals: PopularMeal[];
}

export default function Settings({ popular_meals }: Props) {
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
                                        <span className="relative">{meal.name}</span>
                                    </div>
                                    <span className="w-10 shrink-0 text-right tabular-nums">{meal.times}×</span>
                                </li>
                            ))}
                        </ol>
                    )}
                </section>
            </main>
        </>
    );
}
