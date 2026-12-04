import { describe, expect, it } from 'vitest';
import { causeText, kindText, stateText } from '@/lib/labels';
import type { Labels } from '@/types';

// The client half of crates/wattlark-server/src/ui/labels.rs: the texts come from the `labels`
// shared prop (app/Support/Labels.php); an unknown code still reads as words.

const labels: Labels = {
    causes: { plug_unreachable: 'Plug not answering on the network' },
    kinds: { gap: 'Not recording' },
    states: { gap: 'Not recording', recording: 'Recording' },
    account_status: {},
    machine_kinds: {},
};

describe('labels', () => {
    it('reads known codes from the shared prop', () => {
        expect(causeText(labels, 'plug_unreachable')).toBe(
            'Plug not answering on the network',
        );
        expect(kindText(labels, 'gap')).toBe('Not recording');
        expect(stateText(labels, 'recording')).toBe('Recording');
    });

    it('unknown codes still read as words', () => {
        expect(causeText(labels, 'new_cause')).toBe('Other cause (new_cause)');
        expect(kindText(labels, 'new_kind')).toBe('Other event (new_kind)');
        expect(stateText(labels, 'new_state')).toBe('Unknown state');
    });
});
