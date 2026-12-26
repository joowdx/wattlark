import { ShopTime } from '@/components/ShopTime';

/** When something marked earlier reached the server, where that was later (014 AS5-3, 021 AS5-5). */
export default function ArrivedLater({
    of: { late, ts_ms, arrived_ms },
    tz,
}: {
    of: { late: boolean; ts_ms: number; arrived_ms: number };
    tz: string;
}) {
    return (
        late && (
            <span className="text-muted-foreground">
                Arrived later, at{' '}
                <ShopTime
                    ms={arrived_ms}
                    tz={tz}
                    seconds={false}
                    showZone={false}
                    nowMs={ts_ms}
                />
            </span>
        )
    );
}
