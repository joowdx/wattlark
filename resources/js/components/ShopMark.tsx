import { useState } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { cn } from '@/lib/utils';
import type { ShopIcon } from '@/types';

const GROUNDS: Record<ShopIcon['background'], string> = {
    white: 'bg-white',
    black: 'bg-black',
    transparent: 'bg-transparent',
};

/** By the side of the square in points, with its corners (020 contracts/web-ui.md). */
const SIZES = {
    96: 'size-24 rounded-2xl',
    64: 'size-16 rounded-2xl',
    56: 'size-14 rounded-xl',
    36: 'size-9 rounded-md',
};

/**
 * A shop's icon, whole in a square that holds its place while the picture loads. Without one it is
 * Wattlark's mark. The shop's name always stands beside it, so it says nothing itself.
 */
export default function ShopMark({
    icon,
    size,
}: {
    icon: ShopIcon | null;
    size: keyof typeof SIZES;
}) {
    // The browser draws a frame where a picture failed; the square stays empty instead.
    const [failed, setFailed] = useState<string>();

    if (!icon) {
        return <AppLogoIcon className={SIZES[size]} />;
    }

    return (
        <span
            className={cn(
                'block shrink-0 overflow-hidden',
                GROUNDS[icon.background],
                SIZES[size],
            )}
        >
            {icon.url && (
                <img
                    src={icon.url}
                    alt=""
                    onError={() => setFailed(icon.url)}
                    className={cn(
                        'size-full object-contain p-[7%]',
                        failed === icon.url && 'invisible',
                    )}
                />
            )}
        </span>
    );
}
