/** Groups of four, as the app shows them, so the two screens are easy to compare. */
export function fingerprintGroups(fingerprint: string): string {
    return fingerprint.match(/.{1,4}/g)?.join(' ') ?? '';
}
