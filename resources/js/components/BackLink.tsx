import { Link } from '@inertiajs/react';

/** The way back, always at the top left, above the page's title. */
export function BackLink({ href, children = 'Terug' }: { href: string; children?: string }) {
    return (
        <Link href={href} className="max-w-full self-start text-sm wrap-anywhere opacity-60 hover:opacity-100">
            ← {children}
        </Link>
    );
}
