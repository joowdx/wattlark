import { causeText, useLabels } from '@/lib/labels';

/** A gap cause code in plain words (005 FR-011), e.g. "The meter restarted." */
export default function CauseText({
    code,
    className,
}: {
    code: string;
    className?: string;
}) {
    const labels = useLabels();

    return (
        <span className={className} data-cause={code}>
            {causeText(labels, code)}
        </span>
    );
}
