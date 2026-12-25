import type { ComponentProps } from 'react';
import { cn } from '@/lib/utils';

/**
 * Wattlark's mark, the Split lark: black on white whatever the highlight, and the bolt is the gap in
 * it. The same drawing is in `public/favicon.svg` and in the attendant app's `ic_launcher_foreground.xml`,
 * and `src/support/qr.rs` has it for the middle of a QR code.
 */
export default function AppLogoIcon({
    className,
    ...props
}: ComponentProps<'span'>) {
    return (
        <span
            aria-hidden
            className={cn(
                'grid shrink-0 place-items-center bg-white text-[#111111]',
                className,
            )}
            {...props}
        >
            <svg viewBox="0 0 64 64" fill="currentColor" className="size-[64%]">
                <path d="M25.53 22.52 18.99 41.2h10.9L24.71 56H2Z" />
                <path d="M28 19a13 13 0 0 1 24.6-6L63 19.5 54 24v8a24 24 0 0 1-22.51 23.95L38.91 34.8H28Z" />
            </svg>
        </span>
    );
}
