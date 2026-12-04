import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import type { SharedProps } from '@/types';

/** The frame of Setup and Sign in: the starter kit's simple auth layout. */
export default function AuthLayout({
    title,
    description,
    children,
}: {
    title: string;
    description?: ReactNode;
    children: ReactNode;
}) {
    const { flash } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-6 md:p-10">
            <Head title={title} />
            <main className="w-full max-w-sm">
                <div className="flex flex-col gap-8">
                    <div className="flex flex-col items-center gap-4">
                        <div className="flex flex-col items-center gap-2 font-medium">
                            <div className="mb-1 flex size-9 items-center justify-center rounded-md bg-primary text-primary-foreground">
                                <AppLogoIcon className="size-5" />
                            </div>
                            <span className="text-sm">Wattlark</span>
                        </div>

                        <div className="space-y-2 text-center">
                            <h1 className="text-xl font-medium">{title}</h1>
                            {description && (
                                <p className="text-center text-sm text-muted-foreground">
                                    {description}
                                </p>
                            )}
                        </div>
                    </div>
                    {flash.success && (
                        <p
                            role="status"
                            className="text-center text-sm font-medium text-green-600"
                        >
                            {flash.success}
                        </p>
                    )}
                    {flash.error && (
                        <p
                            role="alert"
                            className="text-center text-sm font-medium text-destructive"
                        >
                            {flash.error}
                        </p>
                    )}
                    {children}
                </div>
            </main>
            <footer className="text-center text-xs text-muted-foreground">
                On the shop network only.
            </footer>
        </div>
    );
}
