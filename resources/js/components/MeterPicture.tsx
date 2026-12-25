import { Magnet, Microchip, Plug } from 'lucide-react';

const NAMES: Record<string, string> = { wired: 'Wired in', clamp: 'Clamp' };

/** How a meter is fitted: in a socket, unless it is one of `NAMES`. */
export default function MeterPicture({ kind }: { kind: string }) {
    return (
        <span
            role="img"
            aria-label={NAMES[kind] ?? 'Smart plug'}
            className="grid size-16 shrink-0 place-items-center rounded-md bg-accent"
        >
            {kind === 'wired' ? (
                <Microchip className="size-7" />
            ) : kind === 'clamp' ? (
                <Magnet className="size-7" />
            ) : (
                <Plug className="size-7" />
            )}
        </span>
    );
}
