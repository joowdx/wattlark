import type { ProfileOption } from '@/types';

/** A profile in words: its name, its version when the key has several, and whether it is validated. */
export function profileLabel(p: ProfileOption, all: ProfileOption[]): string {
    const versions = all.filter((o) => o.key === p.key).length;
    const name = versions > 1 ? `${p.name}, version ${p.version}` : p.name;

    return `${name}, ${p.validated ? 'validated' : 'not validated'}`;
}
