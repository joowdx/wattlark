import { describe, expect, it } from 'vitest';
import { causeText, kindText, stateText, statusText } from '@/lib/labels';
import type { Labels } from '@/types';

// The texts come from the `labels` shared prop (src/http/resources/labels.rs); an unknown code
// still reads as words.

const labels: Labels = {
    causes: { meter_unreachable: 'Meter not answering on the network' },
    kinds: { gap: 'Meter offline' },
    states: { gap: 'Offline', recording: 'Online', relay_off: 'Switched off' },
    account_status: {},
    machine_kinds: {},
    cycles: {},
    statuses: { no_reading: 'No reading', running: 'Running' },
    photos: {} as Labels['photos'],
};

describe('labels', () => {
    it('reads known codes from the shared prop', () => {
        expect(causeText(labels, 'meter_unreachable')).toBe(
            'Meter not answering on the network',
        );
        expect(kindText(labels, 'gap')).toBe('Meter offline');
        expect(stateText(labels, 'recording')).toBe('Online');
        expect(stateText(labels, 'gap')).toBe('Offline');
        expect(stateText(labels, 'relay_off')).toBe('Switched off');
        expect(statusText(labels, 'no_reading')).toBe('No reading');
    });

    it('unknown codes still read as words', () => {
        expect(causeText(labels, 'new_cause')).toBe('Other cause (new_cause)');
        expect(kindText(labels, 'new_kind')).toBe('Other event (new_kind)');
        expect(stateText(labels, 'new_state')).toBe('Unknown state');
        expect(statusText(labels, 'new_status')).toBe('Unknown status');
    });
});
