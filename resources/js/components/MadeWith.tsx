import type { ComponentProps } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { cn } from '@/lib/utils';

/** Wattlark as the maker of the software, where the shop's icon took the place of its mark. */
export default function MadeWith({
    className,
    nameClass,
    ...props
}: ComponentProps<'p'> & { nameClass?: string }) {
    return (
        <p
            className={cn(
                'flex items-center gap-2 text-sm font-semibold text-muted-foreground',
                className,
            )}
            {...props}
        >
            <AppLogoIcon className="size-5 rounded-full" />
            <span className={nameClass}>Wattlark</span>
        </p>
    );
}
