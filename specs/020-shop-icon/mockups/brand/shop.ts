import type { CurrentShop, Frame, FrameMachine, ShopSummary } from '@/types';

const now = Date.now();
const time_zone = 'Asia/Manila';

export const FIRST: ShopSummary = { id: 'fresh-bubbles', name: 'Fresh Bubbles', time_zone };
export const SECOND: ShopSummary = { id: 'suds-corner', name: 'Suds Corner', time_zone };

export const shopOf = (shop: ShopSummary): CurrentShop => ({ ...shop, gap_threshold_s: 10, currency: 'PHP' });

const machine = (name: string, kind: FrameMachine['kind'], code: string, minutes: number): FrameMachine => ({
    id: name,
    name,
    kind,
    device_id: name,
    status: { code, since_ms: now - minutes * 60_000 },
});

export const frame: Frame = {
    server_now_ms: now,
    machines: [
        machine('Washer 1', 'washer', 'running', 18),
        machine('Washer 2', 'washer', 'idle', 42),
        machine('Washer 3', 'washer', 'running', 6),
        machine('Dryer 1', 'dryer', 'running', 25),
        machine('Dryer 2', 'dryer', 'idle', 70),
    ],
    open_shift: { id: 's1', attendant: 'Mia', opened_ms: now - 3 * 3_600_000, expected: { minor: 214000, text: '₱2,140.00' } },
};
