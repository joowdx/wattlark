import type { SharedProps } from '@/types';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        // `errors._code` carries the 001 error code of a refusal next to the field messages.
        errorValueType: string;
        sharedPageProps: SharedProps & {
            [key: string]: unknown;
        };
    }
}
