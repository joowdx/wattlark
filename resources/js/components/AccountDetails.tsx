import { bankText, CODE_KINDS } from '@/lib/labels';
import type { CodeAccount } from '@/types';

/** The account that a payment code names, for its owner to check (015 FR-010). */
export default function AccountDetails({ account }: { account: CodeAccount }) {
    const details = [
        ['Bank or e-wallet', bankText(account.bank)],
        ['Account name', account.account_name ?? 'Not in the code'],
        ['Account ends in', account.account_end],
        ['Kind', CODE_KINDS[account.kind]],
    ];

    return (
        <dl className="grid gap-3 text-sm">
            {details.map(([what, value]) => (
                <div key={what}>
                    <dt className="text-muted-foreground">{what}</dt>
                    <dd className="font-medium break-words">{value}</dd>
                </div>
            ))}
        </dl>
    );
}
