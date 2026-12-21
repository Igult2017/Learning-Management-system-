import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'Single Courses | INTLS Institution',
  description: 'Take individual courses from INTLS\'s accredited degree programs. No application required. Start any month. Finish at your pace.',
  themeColor: '#001731',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <head>
        <link rel="preconnect" href="https://fonts.googleapis.com" />
        <link rel="preconnect" href="https://fonts.gstatic.com" crossOrigin="anonymous" />
        <link href="https://fonts.googleapis.com/css2?family=Jost:wght@200;300;400;500;600;700;800;900&display=swap" rel="stylesheet" />
      </head>
      <body className="font-['Jost'] antialiased">
        {children}
      </body>
    </html>
  );
}