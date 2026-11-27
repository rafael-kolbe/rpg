import { LoginPage } from './account/LoginPage.tsx'
import { RecoverPage } from './account/RecoverPage.tsx'
import { SignUpPage } from './account/SignUpPage.tsx'
import { PlayPage } from './game/PlayPage.tsx'
import { HomePage } from './pages/HomePage.tsx'
import { SandboxPage } from './sandbox/SandboxPage.tsx'
import { WikiPage } from './wiki/WikiPage.tsx'

/** Routes by path. Links are plain `<a href>`: each page loads fresh. */
export function App() {
  switch (window.location.pathname.replace(/\/$/, '')) {
    case '/signup':
      return <SignUpPage />
    case '/login':
      return <LoginPage />
    case '/recover':
      return <RecoverPage />
    case '/play':
      return <PlayPage />
  }
  const wiki = /^\/(sandbox\/)?wiki(?:\/monsters\/([a-z0-9-]+))?\/?$/.exec(window.location.pathname)
  if (wiki) return <WikiPage whole={wiki[1] !== undefined} monster={wiki[2] ?? null} />
  const sandbox = /^\/sandbox(?:\/([a-z0-9-]+))?\/?$/.exec(window.location.pathname)
  if (sandbox) return <SandboxPage scenario={sandbox[1] ?? null} />
  return <HomePage />
}
