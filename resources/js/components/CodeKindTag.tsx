import { Badge } from '@/components/ui/badge';
import type { CodeAccount } from '@/types';

const NAMES: Record<CodeAccount['kind'], string> = {
    personal: 'InstaPay QR',
    business: 'QR Ph',
};

/** What a customer's app calls a code of this kind; on white in every theme, like the code. */
export default function CodeKindTag({ kind }: { kind: CodeAccount['kind'] }) {
    return <Badge className="bg-[#4ade80] text-[#04210f]">{NAMES[kind]}</Badge>;
}
