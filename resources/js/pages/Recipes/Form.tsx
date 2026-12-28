import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { useBasePath } from '../../url';

interface Recipe {
    id?: number;
    name: string;
    ingredients: string[];
    steps: string | null;
}

const field = 'rounded-sm border border-current bg-transparent px-1.5 py-0.5';

export default function Form({ recipe }: { recipe: Recipe }) {
    const base = useBasePath();
    const editing = recipe.id !== undefined;
    const form = useForm({
        name: recipe.name,
        ingredients: recipe.ingredients.join('\n'),
        steps: recipe.steps ?? '',
    });
    const back = editing ? `${base}/recipes/${recipe.id}` : `${base}/recipes`;

    function save(event: FormEvent) {
        event.preventDefault();

        if (editing) {
            form.put(`${base}/recipes/${recipe.id}`);
        } else {
            form.post(`${base}/recipes`);
        }
    }

    function destroy() {
        if (confirm(`Recept "${recipe.name}" verwijderen? Het gerecht blijft op de planning staan.`)) {
            router.delete(`${base}/recipes/${recipe.id}`);
        }
    }

    return (
        <>
            <Head title={editing ? 'Recept bewerken' : 'Nieuw recept'} />

            <main className="mx-auto flex max-w-lg flex-col gap-6 p-3">
                <header className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold">{editing ? 'Recept bewerken' : 'Nieuw recept'}</h1>
                    <Link href={back} className="text-sm opacity-60 hover:opacity-100">
                        Annuleren
                    </Link>
                </header>

                <form onSubmit={save} className="flex flex-col gap-4">
                    <label className="flex flex-col gap-1">
                        <span>Naam</span>
                        <input
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            maxLength={255}
                            autoFocus={!editing && form.data.name === ''}
                            className={field}
                        />
                        {form.errors.name ? (
                            <span className="text-sm text-red-600">{form.errors.name}</span>
                        ) : (
                            <span className="text-sm opacity-60">Zo heet het gerecht op de planning.</span>
                        )}
                    </label>

                    <label className="flex flex-col gap-1">
                        <span>Ingrediënten</span>
                        <textarea
                            value={form.data.ingredients}
                            onChange={(event) => form.setData('ingredients', event.target.value)}
                            rows={8}
                            placeholder={'500 g gehakt\n1 ui'}
                            className={field}
                        />
                        <span className="text-sm opacity-60">Eén ingrediënt per regel.</span>
                    </label>

                    <label className="flex flex-col gap-1">
                        <span>Bereiding</span>
                        <textarea
                            value={form.data.steps}
                            onChange={(event) => form.setData('steps', event.target.value)}
                            rows={8}
                            placeholder="Voor 4 personen."
                            className={field}
                        />
                    </label>

                    <div className="flex items-center justify-between">
                        {editing ? (
                            <button
                                type="button"
                                onClick={destroy}
                                className="text-sm text-red-600 opacity-80 hover:opacity-100"
                            >
                                Verwijderen
                            </button>
                        ) : (
                            <span />
                        )}
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-sm border border-current px-3 py-0.5 disabled:opacity-50"
                        >
                            Opslaan
                        </button>
                    </div>
                </form>
            </main>
        </>
    );
}
