import GapBadge from '@/components/GapBadge';
import MeterPicture from '@/components/MeterPicture';
import { Button } from '@/components/ui/button';
import type { PowerNow } from '@/hooks/usePowerNow';
import { modelText, namesOn } from '@/lib/meters';
import { wattsText } from '@/lib/power';
import type { Machine, MeterRow as Meter } from '@/types';

/** One registered meter, anchored `#meter-{id}`: a button that opens its details. */
export default function MeterRow({
    meter,
    machines,
    power,
    onOpen,
}: {
    meter: Meter;
    machines: Machine[];
    power: PowerNow;
    onOpen: () => void;
}) {
    const names = namesOn([meter], machines);
    const watts = meter.channels
        .map(({ id }) => power(id))
        .filter((w) => w !== null);

    return (
        <li id={`meter-${meter.id}`} data-meter={meter.id}>
            <Button
                variant="ghost"
                className="h-auto w-full justify-start gap-4 rounded-lg bg-[#1c1c1c] p-4.5 text-left text-sm font-normal whitespace-normal"
                onClick={onOpen}
            >
                <MeterPicture kind={meter.kind} />
                <span className="min-w-0 flex-1">
                    <span className="flex flex-wrap items-center gap-2 text-[1.0625rem] font-bold wrap-anywhere">
                        {names.join(', ') || meter.name || 'No machine'}
                        <GapBadge state={meter.state} word={meter.word} />
                    </span>
                    <span className="block text-muted-foreground tabular-nums">
                        {modelText(meter)}
                        {names.length === 0 &&
                            watts.length > 0 &&
                            ` · ${watts.map(wattsText).join(', ')}`}
                    </span>
                </span>
            </Button>
        </li>
    );
}
