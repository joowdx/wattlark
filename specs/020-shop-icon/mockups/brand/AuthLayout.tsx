import type { ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import PictureWall from '@/components/PictureWall';
import { MadeWith, ShopMark, useLook } from './look';

/** The site's own frame of Sign in; new is the shop at the top when the server has one shop. */
export default function AuthLayout({ heading, children }: { heading: ReactNode; children: ReactNode }) {
    const { shops, icons, brand } = useLook();
    const only = shops.length === 1 ? shops[0] : null;
    const icon = only && icons[only.id];
    const whose = icon ? 'this shop' : only ? only.name : 'the shops on this server';

    return (
        <div className="grid min-h-dvh grid-cols-[1.2fr_1fr] bg-card phone:grid-cols-[minmax(0,1fr)] phone:grid-rows-[auto_1fr]">
            <PictureWall />
            <div className="z-10 flex w-full max-w-110 min-w-0 flex-col gap-6 self-center p-8 phone:max-w-none phone:self-start phone:px-4 phone:py-4">
                <main className="flex flex-col gap-6">
                    <div>
                        {icon ? (
                            <p className="mb-5 flex items-center gap-3.5 text-xl font-bold tracking-[-.02em]">
                                <ShopMark icon={icon} className="size-16 rounded-2xl" />
                                <span className="min-w-0 wrap-anywhere">{only.name}</span>
                            </p>
                        ) : (
                            <p className="mb-2.5 flex items-center gap-2 font-semibold">
                                <span className="grid size-7 place-items-center rounded-full bg-primary text-primary-foreground">
                                    <AppLogoIcon className="size-4" />
                                </span>
                                Wattlark
                            </p>
                        )}
                        <h1 className="text-[2.875rem] leading-[1.05] font-bold tracking-[-.05em] text-balance phone:text-4xl">{heading}</h1>
                        <p className="mt-3 text-muted-foreground">The owner of {whose}. Counter staff use the Wattlark app.</p>
                    </div>
                    {children}
                </main>
                <footer className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 text-sm text-muted-foreground">
                    {icon && brand && <MadeWith />}
                    On the shop network only.
                </footer>
            </div>
        </div>
    );
}
