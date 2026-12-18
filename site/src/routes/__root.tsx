import { HeadContent, Link, Outlet, Scripts, createRootRoute } from '@tanstack/react-router'
import type { ReactNode } from 'react'

import { SiteFooter, SiteHeader } from '#/components/SiteChrome'
import { SessionProvider } from '#/lib/session'
import appCss from '../styles.css?url'

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: 'utf-8' },
      { name: 'viewport', content: 'width=device-width, initial-scale=1' },
      { title: 'Siamscape · Old-school adventure on the rivers of Siam' },
      {
        name: 'description',
        content: 'Siamscape is a free browser MMORPG set across Bangkok, Chiang Mai, Bagan and Luang Prabang. Train 21 skills, quest, trade and climb the hiscores.',
      },
      { name: 'theme-color', content: '#14172b' },
    ],
    links: [
      { rel: 'stylesheet', href: appCss },
      { rel: 'icon', type: 'image/svg+xml', href: '/mark.svg' },
    ],
  }),
  shellComponent: RootDocument,
  component: RootLayout,
  notFoundComponent: NotFound,
})

function RootDocument({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <head>
        <HeadContent />
      </head>
      <body>
        {children}
        <Scripts />
      </body>
    </html>
  )
}

function RootLayout() {
  return (
    <SessionProvider>
      <SiteHeader />
      <Outlet />
      <SiteFooter />
    </SessionProvider>
  )
}

function NotFound() {
  return (
    <main className="page narrow">
      <p className="eyebrow">Lost on the river</p>
      <h1>That page drifted away</h1>
      <p>Check the address, or head back to the market square.</p>
      <Link to="/" className="button">
        Back to the landing
      </Link>
    </main>
  )
}
