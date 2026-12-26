import { moneyText } from '@/lib/money';

/** Every name, number and receipt here is made up. */
export type Receipt = { app: string; label: string; ref: string; instapay?: string; amount: number; fee?: number; when: string; to?: string; toName?: string; status: string };
export type Payment = {
    id: string; day: string; time: string; what: string; sold: string; method: string; amount: number; by: string;
    account?: string; ref?: string; source?: 'read' | 'typed' | string; arrived?: string;
    photo?: 'here' | 'waiting' | 'erased'; receipt?: Receipt;
    /** Short for the list, whole for the open payment. */
    wrong?: [short: string, whole: string][];
    off?: 'Undone' | 'Voided sale'; later?: boolean; received?: string;
};

export const pesos = (minor: number) => moneyText(minor, 'PHP');
export const DAYS: Record<string, string> = { '2026-12-27': 'Today, Sunday, December 27', '2026-12-26': 'Yesterday, Saturday, December 26', '2026-12-24': 'Thursday, December 24' };

const GCASH = '0917 555 0142';
const MAYA = 'Maya, ends in 4471';
const by = 'Jun, Counter tablet';

export const PAYMENTS: Payment[] = [
    { id: 'a', day: '2026-12-27', time: '10:35 AM', what: 'Order 12, Ana', sold: '1 × Wash, 1 × Dry', method: 'Maya', amount: 14000, by, account: MAYA, ref: '5D20 77B1 E94C', source: 'read', photo: 'here', later: true, receipt: { app: 'GCash', label: 'Ref No.', ref: '5D20 77B1 E94C', instapay: '305917', amount: 14000, fee: 1500, when: 'Dec 27, 2026, 10:32 AM', to: 'ends in 4471', toName: 'L*** S.', status: 'Sent' } },
    { id: 'b', day: '2026-12-27', time: '9:58 AM', what: 'Order 21, Carla', sold: '2 × Full', method: 'GCash', amount: 36000, by, account: GCASH, ref: '7031 442 908116', source: 'read', photo: 'here', receipt: { app: 'GCash', label: 'Ref No.', ref: '7031 442 908116', amount: 36000, when: 'Dec 20, 2026, 4:15 PM', to: '0917 555 0142', toName: 'LI*A S.', status: 'Sent' }, wrong: [['Receipt from Dec 20', 'The receipt is from Dec 20, 4:15 PM. The payment was taken on Dec 27, 9:58 AM.']] },
    { id: 'c', day: '2026-12-27', time: '9:41 AM', what: '1 × Wash, 2 × Ariel', sold: '1 × Wash, 2 × Ariel', method: 'Cash', amount: 9400, by },
    { id: 'd', day: '2026-12-27', time: '9:20 AM', what: 'Order 20, Ben', sold: '1 × Dry', method: 'GCash', amount: 7000, by, account: GCASH, ref: '7031 442 871530', source: 'typed', received: 'Liza, Dec 27, 10:12 AM' },
    { id: 'e', day: '2026-12-27', time: '1:47 AM', what: 'Order 17, Nilo', sold: '1 × Standard Wash', method: 'GCash', amount: 14000, by, account: GCASH, ref: '204615', source: 'read', photo: 'here', later: true, arrived: '1:52 AM', receipt: { app: 'Maya', label: 'Reference ID', ref: '1F70 0A3C 5521', instapay: '204615', amount: 40000, when: 'Dec 26, 2026, 11:54 PM', to: '0917 555 0142', toName: 'LI*A S.', status: 'Completed' }, wrong: [['Receipt says ₱400.00', 'The receipt says ₱400.00. The payment is ₱140.00.']] },
    { id: 'f', day: '2026-12-26', time: '6:02 PM', what: 'Order 15, Dodong', sold: '1 × Shoe Cleaning', method: 'BPI', amount: 25000, by, account: 'BPI, ends in 0386', ref: '0003 0364 610244', source: 'corrected, read 0003 0364 6102', photo: 'here', receipt: { app: 'LandBank', label: 'Ref. number', ref: '0003 0364 610244', instapay: '610244', amount: 25000, when: 'Dec 26, 2026, 5:59 PM', to: 'ends in 7719', toName: 'R*** M.', status: 'Successful' }, wrong: [['Paid to another account', 'The receipt was paid to an account that ends in 7719. BPI of the shop ends in 0386.']] },
    { id: 'g', day: '2026-12-26', time: '3:26 PM', what: 'Order 14, Paolo', sold: '1 × Wash, 1 × Dry', method: 'Maya', amount: 14000, by, account: MAYA, ref: '7AD1 40EC B92F', source: 'read', photo: 'here', receipt: { app: 'Maya', label: 'Reference ID', ref: '7AD1 40EC B92F', amount: 14000, when: 'Dec 26, 2026, 3:24 PM', to: 'ends in 4471', toName: 'L*** S.', status: 'Completed' }, received: 'Liza, Dec 26, 8:40 PM' },
    { id: 'h', day: '2026-12-26', time: '1:10 PM', what: 'Order 13, Tess', sold: '2 × Wash', method: 'GCash', amount: 14000, by, account: GCASH, ref: '7030 981 220467', source: 'read', photo: 'waiting', off: 'Undone', later: true },
    { id: 'i', day: '2026-12-26', time: '11:05 AM', what: '1 × Folding', sold: '1 × Folding', method: 'Cash', amount: 3000, by: 'Liza, Counter' },
    { id: 'j', day: '2026-12-24', time: '5:48 PM', what: 'Order 11, Mia', sold: '1 × Full', method: 'GCash', amount: 18000, by, account: GCASH, ref: '7029 115 640983', source: 'read', photo: 'here', receipt: { app: 'GCash', label: 'Ref No.', ref: '7029 115 640983', amount: 18000, when: 'Dec 24, 2026, 5:46 PM', to: '0917 555 0142', toName: 'LI*A S.', status: 'Sent' }, received: 'Liza, Dec 26, 8:41 PM' },
];

/** Spaces, hyphens and capital letters do not matter; InstaPay numbers are compared by their last six digits. */
const plain = (text = '') => text.replace(/[\s-]/g, '').toLowerCase();
export const hasNumber = (p: Payment, typed: string) => {
    const t = plain(typed);
    const instapay = plain(p.receipt?.instapay);

    return plain(p.ref).includes(t) || plain(p.receipt?.ref).includes(t) || instapay.includes(t) || (t.length >= 6 && instapay.length >= 6 && instapay.slice(-6) === t.slice(-6));
};
