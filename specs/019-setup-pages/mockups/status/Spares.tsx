import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PlugPicture } from '../plugs/kit';
import { NOW, TZ } from './data';
import type { Plug } from './data';

/** The plugs on no machine, as Setup, Plugs lists them, with the power that tells which one is which. */
export default function Spares({ plugs, onFit }: { plugs: Plug[]; onFit: (plug: Plug) => void }) {
    return (
        <ul className="flex flex-col gap-3">
            {plugs.map((plug) => (
                <Row
                    key={plug.mac}
                    picture={<PlugPicture />}
                    title={
                        <span className="flex flex-wrap items-center gap-2">
                            {plug.model}
                            <Badge variant={plug.watts === null ? 'secondary' : 'outline'}>{plug.watts === null ? 'Offline' : 'Online'}</Badge>
                        </span>
                    }
                    actions={
                        <Button variant="outline" onClick={() => onFit(plug)}>
                            Choose machine
                        </Button>
                    }
                >
                    <p className="text-foreground tabular-nums">
                        {plug.watts === null ? (
                            <>
                                Not answering since <ShopTime ms={plug.sinceMs} tz={TZ} nowMs={NOW} seconds={false} showZone={false} />
                            </>
                        ) : (
                            <>
                                <b>{plug.watts} W</b> · 229.4 V · {(plug.watts / 229.4).toFixed(2)} A
                            </>
                        )}
                    </p>
                    <p className="flex flex-wrap gap-x-3 tabular-nums">
                        <span>{plug.ip}</span>
                        <span>{plug.mac}</span>
                    </p>
                </Row>
            ))}
        </ul>
    );
}
