import { createContext, useContext, useEffect, useState } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { cn } from '@/lib/utils';
import type { ShopSummary } from '@/types';

export type Behind = 'white' | 'black' | 'fitting';

export type Look = {
    shops: ShopSummary[];
    currentId: string;
    /** The saved icon of each shop that has one. */
    icons: Record<string, string | null>;
    /** What is chosen in the form and not saved yet; null takes the icon away. */
    draft: string | null | undefined;
    setDraft: (icon: string | null | undefined) => void;
    save: () => void;
    said?: string;
    behind: Behind;
    /** Whether Wattlark's mark and name stand at the bottom once the shop has an icon. */
    brand: boolean;
};

export const LookContext = createContext<Look | null>(null);
export const useLook = () => useContext(LookContext)!;

/** Whether a picture is so light that it is lost on white; its see-through parts do not count. */
async function isLight(icon: string) {
    const img = new Image();
    img.src = icon;
    await img.decode();
    const side = 64;
    const paper = new OffscreenCanvas(side, side).getContext('2d')!;
    paper.drawImage(img, 0, 0, side, side);
    const { data } = paper.getImageData(0, 0, side, side);
    let seen = 0;
    let light = 0;

    for (let i = 0; i < data.length; i += 4) {
        seen += data[i + 3];
        light += data[i + 3] * (0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2]);
    }

    return light / seen > 215;
}

function useBlack(icon: string | null | undefined, behind: Behind) {
    const [light, setLight] = useState<string>();

    useEffect(() => {
        if (icon) {
            isLight(icon).then((is) => is && setLight(icon), () => {});
        }
    }, [icon]);

    return behind === 'black' || (behind === 'fitting' && light === icon);
}

/** A shop's icon, whole in its square; without one, Wattlark's mark. */
export function ShopMark({ icon, className }: { icon: string | null | undefined; className: string }) {
    const black = useBlack(icon, useLook().behind);

    return icon ? (
        <span className={cn('grid shrink-0 overflow-hidden', black ? 'bg-black' : 'bg-white', className)}>
            <img src={icon} alt="" className="size-full object-contain p-[7%]" />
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
