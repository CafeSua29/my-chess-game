import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import { Boundary } from './app/Boundary';
import { WindowBar } from './features/window/WindowBar';
import { feelLikeAGame, watchWindow } from './features/window/appWindow';
import './styles/styles.css';
import './features/setup/setup.css';
import './shared/board/ground.css';
import './shared/board/aids.css';
import './features/club/club.css';
import './features/ladder/ladder.css';
import './features/match/play.css';
import './features/study/study.css';
import './features/quest/quest.css';
import './shared/board/synergy.css';
import './features/window/window.css';
import './styles/phone.css';

const root = document.getElementById('root');
if (!root) throw new Error('index.html has no #root element');

watchWindow();
feelLikeAGame();

createRoot(root).render(
  <StrictMode>
    {/* Outside of the boundary: a game that cannot be drawn can still be moved and closed. */}
    <WindowBar />
    <Boundary>
      <App />
    </Boundary>
  </StrictMode>,
);
