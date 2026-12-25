export type Account = { id: string; username: string; setMs: number; refused: boolean };
export type Machine = { id: string; name: string; kind: 'washer' | 'dryer' };
export type Plug = { mac: string; model: string; ip: string; machine: string | null; word: 'Online' | 'Offline' | 'Switched off' };
export type Found = { mac: string; model: string; ip: string; supported: boolean };
export type Outcome = 'found' | 'none' | 'refused' | 'running';

export const TZ = 'Asia/Manila';
export const NOW = Date.parse('2026-12-25T09:12:40+08:00');

export const MACHINES: Machine[] = [
    { id: 'w1', name: 'Washer 1', kind: 'washer' },
    { id: 'w2', name: 'Washer 2', kind: 'washer' },
    { id: 'w3', name: 'Washer 3', kind: 'washer' },
    { id: 'd1', name: 'Dryer 1', kind: 'dryer' },
    { id: 'd2', name: 'Dryer 2', kind: 'dryer' },
];

export const ACCOUNT: Account = {
    id: 'a1',
    username: 'liza@example.com',
    setMs: Date.parse('2026-12-02T10:24:00+08:00'),
    refused: false,
};

export const PLUGS: Plug[] = [
    { mac: 'AA:BB:CC:DD:EE:01', model: 'P110', ip: '192.168.1.21', machine: 'w1', word: 'Online' },
    { mac: 'AA:BB:CC:DD:EE:02', model: 'P110', ip: '192.168.1.22', machine: 'w2', word: 'Online' },
    { mac: 'AA:BB:CC:DD:EE:03', model: 'P110M', ip: '192.168.1.23', machine: 'd1', word: 'Offline' },
];

export const FOUND: Found[] = [
    { mac: 'AA:BB:CC:DD:EE:01', model: 'P110', ip: '192.168.1.21', supported: true },
    { mac: 'AA:BB:CC:DD:EE:04', model: 'P110M', ip: '192.168.1.24', supported: true },
    { mac: 'AA:BB:CC:DD:EE:05', model: 'P110M', ip: '192.168.1.25', supported: true },
    { mac: 'AA:BB:CC:DD:EE:06', model: 'HS100', ip: '192.168.1.26', supported: false },
];

export const count = (n: number, one: string) => `${n} ${one}${n === 1 ? '' : 's'}`;
