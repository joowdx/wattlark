import { modelText, namesText } from '@/lib/meters';
import type { MachineStatus } from '@/types';
import type { StatusMeter } from '@/types/status';

/** What to do about a machine that is not read, and the word on the button that does it. */
export type Fix = { advice: string; button?: string };

const AGAIN = 'Reading starts again by itself.';
const FIND: Fix = {
    advice: 'Check that it has power, then look for it on the network.',
    button: 'Find meter',
};

/** By the cause, or by the status where there is none. */
const FIXES: Partial<Record<string, Fix>> = {
    meter_unreachable: FIND,
    meter_restarted: FIND,
    router_unreachable: { advice: `Check that the router is on. ${AGAIN}` },
    server_offline: {
        advice: `Check the server's cable or Wi-Fi. ${AGAIN}`,
    },
    no_meter: {
        advice: 'It is recorded once it has a meter.',
        button: 'Add a meter',
    },
};

/** Whether nothing is recorded for a machine until something is done or comes back. */
export function needsLook({ code }: MachineStatus): boolean {
    return code === 'offline' || code === 'no_meter' || code === 'no_reading';
}

type ReadWith = Pick<StatusMeter, 'maker' | 'model' | 'account'>;

/** What to do about a status that needs a look, for the machines that the meter stopped. */
export function fixFor(
    { code, cause }: MachineStatus,
    machines: string[],
    meter: ReadWith | null,
): Fix {
    if (meter && cause === 'auth_failed') {
        return {
            advice: meter.account
                ? `The password of ${meter.account.login} was refused.`
                : `${modelText(meter)} refused its password.`,
            button: 'New password',
        };
    }

    if (cause === 'meter_error') {
        return {
            advice: `This meter answers, but tells nothing for ${namesText(machines)}. Check its clamp or wire.`,
        };
    }

    return FIXES[cause ?? code] ?? { advice: AGAIN };
}
