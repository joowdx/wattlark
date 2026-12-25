import './app.css';
import { createRoot } from 'react-dom/client';
import Login from '@/pages/Login';

// The site's own sign-in page; only the wall of pictures beside it is new (PictureWall.tsx).
createRoot(document.getElementById('app')!).render(<Login />);
