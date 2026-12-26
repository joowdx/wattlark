import { Banknote, ImageOff } from 'lucide-react';
import type { TakenPayment } from '@/types';

/** The receipt in front of a payment, or a sign that there is none to see. */
export default function ReceiptThumb({ payment }: { payment: TakenPayment }) {
    if (payment.photo === 'here' && payment.photo_url) {
        return (
            <img
                src={payment.photo_url}
                alt=""
                loading="lazy"
                className="h-12 w-9 shrink-0 rounded-sm object-cover"
            />
        );
    }

    const Icon = payment.method ? ImageOff : Banknote;

    return (
        <span
            aria-hidden="true"
            className="grid h-12 w-9 shrink-0 place-items-center rounded-sm bg-white/7 text-muted-foreground"
        >
            <Icon className="size-4" />
        </span>
    );
}
