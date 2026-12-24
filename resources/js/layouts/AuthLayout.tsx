import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import PictureWall from '@/components/PictureWall';

/** The frame of the pages without a side panel: Sign in, Setup and the error page. */
export default function AuthLayout({
    title,
    heading = title,
    label = 'Wattlark',
    description,
    children,
}: {
    /** The browser tab's title. */
    title: string;
    /** The large words, when they are not the title. */
    heading?: ReactNode;
    /** The small words above the heading. */
    label?: ReactNode;
    description?: ReactNode;
    children: ReactNode;
}) {
    const { flash } = usePage();

    return (
        <div className="grid min-h-dvh grid-cols-[1.2fr_1fr] bg-card phone:grid-cols-[minmax(0,1fr)] phone:grid-rows-[auto_1fr]">
            <Head title={title} />
            <PictureWall />
            <div className="z-10 flex w-full max-w-110 min-w-0 flex-col gap-6 self-center p-8 phone:max-w-none phone:self-start phone:px-4 phone:py-4">
                <main className="flex flex-col gap-6">
                    <div>
                        <p className="mb-2.5 flex items-center gap-2 font-semibold tabular-nums">
                            <span className="grid size-7 place-items-center rounded-full bg-primary text-primary-foreground">
                                <AppLogoIcon className="size-4" />
                            </span>
                            {label}
                        </p>
                        <h1 className="text-[2.875rem] leading-[1.05] font-bold tracking-[-.05em] text-balance phone:text-4xl">
                            {heading}
                        </h1>
                        {description && (
                            <p className="mt-3 text-muted-foreground">
                                {description}
                            </p>
                        )}
                    </div>
                    {flash?.success && (
                        <p role="status" className="font-semibold text-good">
                            {flash.success}
                        </p>
                    )}
                    {flash?.error && (
                        <p
                            role="alert"
                            className="font-semibold text-destructive"
                        >
                            {flash.error}
                        </p>
                    )}
                    {children}
                </main>
                <footer className="text-sm text-muted-foreground">
                    On the shop network only.
                </footer>
            </div>
        </div>
    );
}
