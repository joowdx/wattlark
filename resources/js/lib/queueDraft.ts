import type { QueueStep } from '@/types';

// The steps of a queue while its form is open (028 US1, US5).

export type DraftStep = {
    /** Of its row in the form. */
    key: string;
    /** None until it is saved. */
    id?: string;
    name: string;
};

let made = 0;

export const newStep = (name: string): DraftStep => ({
    key: `new-step-${made++}`,
    name,
});

export const sentSteps = (steps: DraftStep[]) =>
    steps.map(({ id, name }) => ({ ...(id && { id }), name }));

/** The saved steps that are gone, how many orders each has, and the step that these go back to. */
export function removedSteps(
    saved: QueueStep[],
    steps: DraftStep[],
    orders: Record<string, number>,
) {
    const kept = ({ id }: QueueStep) => steps.find((s) => s.id === id);

    return saved.flatMap((step, at) =>
        kept(step)
            ? []
            : {
                  id: step.id,
                  name: step.name,
                  orders: orders[step.id] ?? 0,
                  to: saved
                      .slice(0, at)
                      .flatMap((s) => kept(s) ?? [])
                      .at(-1)?.name,
              },
    );
}
