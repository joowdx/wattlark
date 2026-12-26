import type { Receipt } from './data';
import { pesos } from './data';

/** Stands for the photo of a customer's receipt. */
export default function ReceiptPicture({ of: r, className = '' }: { of: Receipt; className?: string }) {
    const rows = [['Date', r.when], ['Paid to', r.to], ['Name', r.toName], [r.label, r.ref], ['InstaPay Ref. No.', r.instapay], ['Fee', r.fee && pesos(r.fee)]].filter(([, v]) => v) as [string, string][];

    return (
        <svg viewBox="0 0 300 400" role="img" aria-label={`Receipt from ${r.app}`} className={className}>
            <rect width="300" height="400" fill="#17181a" />
            <g transform="rotate(-1.2 150 200)" fontFamily="inherit">
                <rect x="28" y="16" width="244" height="400" rx="26" fill="#f4f3ef" />
                <text x="150" y="62" textAnchor="middle" fontSize="17" fontWeight="700" fill="#33363b">{r.app}</text>
                <text x="150" y="110" textAnchor="middle" fontSize="33" fontWeight="700" fill="#1c1e21">{pesos(r.amount)}</text>
                <text x="150" y="134" textAnchor="middle" fontSize="13" fill="#4b6b3c">{r.status}</text>
                <line x1="48" x2="252" y1="156" y2="156" stroke="#d5d3cb" />
                {rows.map(([k, v], i) => (
                    <g key={k} transform={`translate(0 ${184 + i * 31})`} fontSize="11.5">
                        <text x="48" fill="#6b6e73">{k}</text>
                        <text x="252" textAnchor="end" fontWeight="600" fill="#26282c">{v}</text>
                    </g>
                ))}
            </g>
        </svg>
    );
}
