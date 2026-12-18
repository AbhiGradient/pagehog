import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import './fonts.css';
import '../../assets/themes/tokens.css';
import '../ui/ui.css';
import './app.css';
import { App } from './App';

const container = document.getElementById('root');
if (!container) throw new Error('Root element missing');
createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
