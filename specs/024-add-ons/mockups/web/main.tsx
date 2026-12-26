import { createRoot } from 'react-dom/client';
import PageHeader from '@/components/PageHeader';
import Counter from './Counter';
import './app.css';

createRoot(document.getElementById('app')!).render(
    <main className="mx-auto max-w-[90rem] p-6 phone:p-3">
        <PageHeader label="Counter" title="Counter" />
        <Counter />
    </main>,
);
