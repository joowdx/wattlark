import { Head } from '@inertiajs/react';

// The Inertia error page for 403, 404 and 500 (contracts/ui-pages.md). Kept plain until the
// approved design (DESIGN.md) gives it a layout; it uses only theme tokens.

const TITLES: Record<number, string> = {
    403: 'Refused',
    404: 'Not found',
    500: 'Something went wrong',
};

export default function ErrorPage({
    status,
    message,
}: {
    status: number;
    message: string;
}) {
    const title = TITLES[status] ?? 'Error';

    return (
        <main className="mx-auto flex min-h-svh max-w-lg flex-col justify-center gap-4 p-6">
            <Head title={title} />
            <p className="font-mono text-sm text-muted-foreground">{status}</p>
            <h1 className="text-2xl font-semibold text-foreground">{title}</h1>
            <p className="text-foreground">{message}</p>
            <div>
                <button
                    type="button"
                    onClick={() => window.history.back()}
                    className="min-h-11 rounded-md border border-border bg-background px-4 text-sm font-medium text-foreground hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                >
                    Go back
                </button>
            </div>
        </main>
    );
}
