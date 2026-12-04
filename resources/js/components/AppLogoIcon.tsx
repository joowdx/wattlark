import { Zap } from 'lucide-react';
import type { LucideProps } from 'lucide-react';

/** The Wattlark mark: a bolt, drawn inline so nothing is fetched. */
export default function AppLogoIcon(props: LucideProps) {
    return <Zap aria-hidden {...props} />;
}
