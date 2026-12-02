interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <main className="flex min-h-screen items-center justify-center gap-4 px-6">
            <span className="border-r border-current/20 pr-4 text-lg font-medium">{error.status}</span>
            <p className="text-sm">{error.message}</p>
        </main>
    );
}
