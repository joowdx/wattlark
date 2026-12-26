/** Case, `_` and `/` don't count, so "new york" finds America/New_York. */
const plain = (text: string) => text.toLowerCase().replace(/[_/]/g, ' ');

/** Keeps the options that contain what is typed, in the order given. */
export const matches = (_: string, search: string, [text]: string[] = []) =>
    plain(text).includes(plain(search.trim())) ? 1 : 0;
