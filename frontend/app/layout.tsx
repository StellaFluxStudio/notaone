import type { Metadata } from 'next'
import { Inter, Playfair_Display } from 'next/font/google'
import './globals.css'

const inter = Inter({ subsets: ['latin'], variable: '--font-sans' })
const playfair = Playfair_Display({ subsets: ['latin'], variable: '--font-serif' })

export const metadata: Metadata = {
  title: 'SmartTODO',
  description: 'AI-powered personal productivity management system',
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="zh-CN" className={`${inter.variable} ${playfair.variable} antialiased`}>
      <body className="bg-gradient-to-br from-neutral-50 to-neutral-100 text-neutral-800 h-screen w-screen overflow-hidden">
        {children}
      </body>
    </html>
  )
}
