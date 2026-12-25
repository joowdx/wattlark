import { createContext, useContext } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { cn } from '@/lib/utils';
import type { ShopSummary } from '@/types';

export type Background = 'white' | 'black' | 'transparent';
export type ShopIcon = { picture: string; background: Background };

export type Look = {
    shops: ShopSummary[];
    currentId: string;
    /** The saved icon of each shop that has one. */
    icons: Record<string, ShopIcon | null>;
    /** What is chosen in the form and not saved yet; null takes the icon away. */
    draft: ShopIcon | null | undefined;
    setDraft: (icon: ShopIcon | null | undefined) => void;
    save: () => void;
    said?: string;
    /** Whether Wattlark's mark and name stand at the bottom once the shop has an icon. */
    brand: boolean;
};

export const LookContext = createContext<Look | null>(null);
export const useLook = () => useContext(LookContext)!;

const GROUNDS: Record<Background, string> = { white: 'bg-white', black: 'bg-black', transparent: '' };

/** A shop's icon, whole in its square; without one, Wattlark's mark. */
export function ShopMark({ icon, className }: { icon: ShopIcon | null | undefined; className: string }) {
    return icon ? (
        <span className={cn('grid shrink-0 overflow-hidden', GROUNDS[icon.background], className)}>
            <img src={icon.picture} alt="" className="size-full object-contain p-[7%]" />
        </span>
    ) : (
        <span className={cn('grid shrink-0 place-items-center bg-primary text-primary-foreground', className)}>
            <AppLogoIcon className="size-[55%] text-primary-foreground" />
        </span>
    );
}

/** Wattlark, as the maker of the software. */
export function MadeWith({ className, nameClass }: { className?: string; nameClass?: string }) {
    return (
        <p className={cn('flex items-center gap-2 text-sm font-semibold text-muted-foreground', className)}>
            <span className="grid size-6 shrink-0 place-items-center rounded-full bg-primary text-primary-foreground">
                <AppLogoIcon className="size-3.5" />
            </span>
            <span className={nameClass}>Wattlark</span>
        </p>
    );
}
