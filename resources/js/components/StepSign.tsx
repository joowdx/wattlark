import StageSign from '@/components/StageSign';
import type { Sign } from '@/lib/queueParts';

const STAIRS = [0, 1, 2, 3, 4];

/** The sign of a group of the Queue; an owner's step has a stair, lit up to it (028). */
export default function StepSign({ sign }: { sign: Sign }) {
    if ('stage' in sign) {
        return <StageSign stage={sign.stage} />;
    }

    return (
        <svg
            aria-hidden="true"
            data-sign={`stair-${sign.stair}`}
            viewBox="0 0 32 32"
            className="size-9 shrink-0 rounded-lg"
            style={{ backgroundColor: '#6b3a7a' }}
            fill="#fff"
        >
            {STAIRS.map((i) => (
                <rect
                    key={i}
                    x={5 + i * 4.6}
                    y={20 - i * 3.2}
                    width="3.4"
                    height={6 + i * 3.2}
                    rx="1"
                    opacity={i < sign.stair ? 1 : 0.3}
                />
            ))}
        </svg>
    );
}
