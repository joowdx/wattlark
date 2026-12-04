import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedProps } from '@/types';

/** The frame of Setup and Sign in (the SignIn mock-up): wordmark, title, the form, a footer. */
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
        <div className="mx-auto flex min-h-svh max-w-md flex-col bg-background px-5 pt-14 pb-6">
            <Head title={title} />
            <div className="border-b border-rule pb-3.5 text-[15px] font-semibold">
                Wattlark
            </div>

            <main className="flex flex-col">
                <h1 className="mt-10 mb-1.5 text-[32px] leading-[1.1] font-semibold tracking-[-0.02em]">
                    {title}
                </h1>
                {description && (
                    <p className="mb-7 text-[15px] text-muted-foreground">
                        {description}
                    </p>
                )}
                {flash.success && (
                    <p role="status" className="mb-4 text-[15px]">
                        {flash.success}
                    </p>
                )}
                {flash.error && (
                    <p role="alert" className="mb-4 text-[15px] font-semibold">
                        {flash.error}
                    </p>
                )}
                {children}
            </main>

            <footer className="mt-auto border-t border-border pt-3.5 text-[13px] text-muted-foreground">
                On the shop network only.
            </footer>
        </div>
    );
}
