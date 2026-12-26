// The search of the Counter (025 R10). The app finds the same in sale/ItemSearch.kt, and both are
// tested over tests/fixtures/item_search.json.

/** The words of a name or of what was typed: letters and numbers, in small letters. */
const wordsOf = (text: string): string[] =>
    text.toLowerCase().match(/[\p{L}\p{M}\p{N}]+/gu) ?? [];

/**
 * The items that have, for every word that was typed, a word that starts with it. Null when no word
 * was typed, which is no search.
 */
export function searchItems<T extends { name: string }>(
    items: T[],
    typed: string,
): T[] | null {
    const wanted = wordsOf(typed);

    if (wanted.length === 0) {
        return null;
    }

    return items.filter(({ name }) => {
        const words = wordsOf(name);

        return wanted.every((start) =>
            words.some((word) => word.startsWith(start)),
        );
    });
}
