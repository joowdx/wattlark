import type { ComponentProps } from 'react';

// Stands for Inertia, which needs a server: the words the server sends, and links that stay here.

const labels = {
    statuses: {
        running: 'Running',
        finished: 'Finished',
        idle: 'Idle',
        offline: 'Offline',
        no_reading: 'No reading',
        connecting: 'Connecting',
        no_plug: 'No plug',
    },
    states: { recording: 'Online', gap: 'Offline' },
    causes: {
        plug_unreachable: 'Plug not answering on the network',
        auth_failed: 'Plug refused the account password',
        router_unreachable: 'Server cannot reach the router',
    },
    cycles: {
        spans_gap: 'Metering gap during the cycle',
        profile_not_validated: 'General profile, not checked on this machine',
    },
    kinds: {},
};

export const usePage = () => ({ props: { labels }, url: '/' });
export const router = { reload() {}, visit() {} };
export const Form = 'form';

export function Link({ onClick, ...rest }: ComponentProps<'a'>) {
    return (
        <a
            {...rest}
            onClick={(e) => {
                e.preventDefault();
                onClick?.(e);
            }}
        />
    );
}
