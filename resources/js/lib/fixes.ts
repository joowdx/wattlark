import type { MachineStatus } from '@/types';

/**
 * What to do about a machine that is not read, the word on the button that does it, and the words of
 * the advice that do it where there is no button.
 */
export type Fix = { advice: string; button?: string; link?: string };

const AGAIN = 'Reading starts again by itself.';
const SCAN: Fix = {
    advice: 'Check that it has power, then scan the network for it.',
    button: 'Scan the network',
    link: 'scan the network',
};

/** By the cause, or by the status where there is none. */
const FIXES: Partial<Record<string, Fix>> = {
    meter_unreachable: SCAN,
    meter_restarted: SCAN,
    router_unreachable: { advice: `Check that the router is on. ${AGAIN}` },
    server_offline: {
        advice: `Check the server's cable or Wi-Fi. ${AGAIN}`,
    },
    no_meter: {
        advice: 'It is recorded once a meter is fitted.',
        button: 'Fit a meter',
    },
};

/** Whether nothing is recorded for a machine until something is done or comes back. */
export function needsLook({ code }: MachineStatus): boolean {
    return code === 'offline' || code === 'no_meter' || code === 'no_reading';
}

/** What to do about a status that needs a look; `login` is the account its meter is read with. */
export function fixFor(
    { code, cause }: MachineStatus,
    login = 'its account',
): Fix {
    if (cause === 'auth_failed') {
        return {
            advice: `Enter the new password of ${login}.`,
            button: 'New password',
            link: 'new password',
        };
    }

    return FIXES[cause ?? code] ?? { advice: AGAIN };
}
