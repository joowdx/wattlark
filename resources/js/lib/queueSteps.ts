import { namesOf } from '@/lib/orderThings';
import { runName } from '@/lib/queue';
import type {
    NoEffect,
    OrderRow,
    OrderStep,
    RunRow,
    Running,
    RunSent,
} from '@/types';

/** What was sold, by its name; without the order, or when it has no such run, by its kind. */
function runText({ kind, no }: RunSent, runs: RunRow[] = []) {
    const sold = runs.find((r) => r.kind === kind && r.no === no);

    if (sold) {
        return runName(sold, runs);
    }

    const name = kind === 'washer' ? 'Wash' : 'Dry';

    return no > 1 ? `${name} ${no}` : name;
}

/** What somebody marked: `Wash put in Washer 2`. */
export function stepText(
    step: OrderStep,
    steps: OrderStep[],
    order: OrderRow,
): string {
    const undone = steps.find((s) => s.id === step.undoes);

    return undone
        ? `Took back: ${stepText(undone, steps, order)}`
        : plainStepText(step, order.runs, namesOf(order, step.things ?? []));
}

/** The same without the order: which step an undo takes back is not known. */
export function plainStepText(
    step: Pick<OrderStep, 'step' | 'run' | 'machine' | 'step_name'>,
    runs?: RunRow[],
    /** Of what it was marked on, when that is known. */
    names = '',
): string {
    const run = step.run ? runText(step.run, runs) : '';
    const machine = step.machine ?? 'an unknown machine';

    switch (step.step) {
        case 'put_in':
            return `${run} put in ${machine}`;
        case 'move':
            return `${run} is in ${machine} instead`;
        case 'take_out':
            return `${run} taken out`;
        case 'still_in':
            return `${run} still in its machine`;
        case 'not_done':
            return `${run} not done`;
        case 'packed':
            return 'Packed';
        case 'started':
            return markText(names, step.step_name ?? 'Started');
        case 'finished':
            return markText(names, step.step_name ?? 'Ready');
        case 'released':
            return names ? `Released: ${names}` : 'Released';
        case 'named':
            return 'Name written';
        case 'undo':
            return 'Took a step back';
    }
}

const markText = (names: string, to: string) =>
    names ? `${names}: ${to}` : to;

/** What was said about the machine of a step, after its text. */
export const SAID: Record<Running, string> = {
    in_it: '. It was already running.',
    stopped: '. The machine had stopped.',
};

/** Why a step had no effect, to follow a colon. */
export const WHY: Record<NoEffect, string> = {
    already_put_in: 'it was already put in a machine.',
    not_put_in: 'it was not put in a machine yet.',
    not_in_machine: 'it was not in a machine.',
    not_waiting: 'it did not wait for a machine any more.',
    runs_waiting: 'a wash or a dry was not marked yet.',
    packed: 'the order was already packed.',
    released: 'the order was already released.',
    not_last: 'other steps were marked after that one.',
    no_such_run: 'the order has no such wash or dry.',
    no_service: 'the order has nothing in that queue.',
    already_started: 'it was already in that step or further.',
    not_started: 'it was not in the step before yet.',
    already_finished: 'it was already ready.',
};
