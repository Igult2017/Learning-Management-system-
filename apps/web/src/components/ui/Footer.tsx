'use client';

import { defaultSiteContent } from '@/config/siteContent';

type FooterConfig = typeof defaultSiteContent.footer;

interface FooterProps {
  config?: FooterConfig;
}

export default function Footer({ config = defaultSiteContent.footer }: FooterProps) {
  return (
    <footer className="footer" role="contentinfo">
      <div className="footer-grid">
        <div className="footer-brand">
          <svg className="footer-logo" viewBox="0 0 280 30" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
            <text x="0" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="24" fontWeight="700" fill="white">{config.brand.logo.text}</text>
            <text x="65" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="11" fontWeight="500" fill="#0070f0" letterSpacing="0.5">{config.brand.logo.subtext}</text>
          </svg>
          <p>
            {config.brand.description}
          </p>
          <div className="footer-social">
            {config.brand.socialIcons.map((icon) => (
              <a key={icon.name} href={icon.href} aria-label={icon.name} style={{ color: 'white' }}>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  <path d={icon.path} />
                </svg>
              </a>
            ))}
          </div>
        </div>

        {config.columns.map((column) => (
          <div key={column.title} className="footer-column">
            <h4>{column.title}</h4>
            <ul>
              {column.links.map((link) => (
                <li key={link.label}>
                  <a href={link.href}>{link.label}</a>
                </li>
              ))}
            </ul>
          </div>
        ))}

      </div>

      <div className="footer-bottom">
        <p>{config.copyright}</p>
        <nav className="footer-bottom-links" aria-label="Legal links">
          {config.bottomLinks.map((link) => (
            <a key={link.label} href={link.href}>{link.label}</a>
          ))}
        </nav>
      </div>
    </footer>
  );
}