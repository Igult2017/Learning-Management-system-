'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';
import { defaultSiteContent } from '@/config/siteContent';

type HeaderConfig = typeof defaultSiteContent.header;

interface HeaderProps {
  config?: HeaderConfig;
}

export default function Header({ config = defaultSiteContent.header }: HeaderProps) {
  const [utilityHidden, setUtilityHidden] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const handleScroll = () => {
      setScrolled(window.scrollY > 20);
    };
    window.addEventListener('scroll', handleScroll);
    return () => window.removeEventListener('scroll', handleScroll);
  }, []);

  const handleExternalLink = (href: string, external?: boolean, onClick?: string) => {
    if (onClick) {
      // eslint-disable-next-line no-eval
      eval(onClick);
      return;
    }
    if (external) {
      window.location.href = href;
      return;
    }
  };

  return (
    <header className={`header ${utilityHidden ? 'utility-hidden' : ''} ${scrolled ? 'scrolled' : ''}`}>
      {/* Utility Bar - compact */}
      <div className="cmp-header__utility">
        <div className="container utility-inner">
          <div className="utility-left">
            <div className="cmp-header__phone">
              <a href={`tel:${config.utilityBar.phone.replace(/\D/g, '')}`} aria-label={config.utilityBar.phoneLabel}>
                <span className="cmp-header__phone-icon" aria-hidden="true"></span>
                {config.utilityBar.phone}
              </a>
            </div>
            <nav className="canvas-links" aria-label="Canvas links">
              {config.utilityBar.canvasLinks.map((link, index) => (
                <React.Fragment key={index}>
                  <a
                    href={link.href}
                    target={link.external ? '_blank' : undefined}
                    rel={link.external ? 'noopener noreferrer' : undefined}
                    onClick={(e) => link.external && handleExternalLink(link.href, link.external)}
                  >
                    {link.label}
                  </a>
                  {index < config.utilityBar.canvasLinks.length - 1 && (
                    <span className="divider" aria-hidden="true">|</span>
                  )}
                </React.Fragment>
              ))}
            </nav>
          </div>
          <div className="search-box" role="search">
            <input
              type="search"
              placeholder={config.utilityBar.searchPlaceholder}
              aria-label="Search INTLS"
              autoComplete="off"
            />
          </div>
          <div className="utility-right">
            <div className="cmp-header__login">
              <div className="cmp-header__login-icon-container">
                <span className="cmp-header__login-icon" aria-hidden="true"></span>
              </div>
              <a
                className="cmp-header__login-link"
                href={config.utilityBar.loginLink.href}
                target={config.utilityBar.loginLink.external ? '_blank' : undefined}
                rel={config.utilityBar.loginLink.external ? 'noopener noreferrer' : undefined}
                onClick={(e) => config.utilityBar.loginLink.external && handleExternalLink(config.utilityBar.loginLink.href, config.utilityBar.loginLink.external)}
              >
                {config.utilityBar.loginLink.label}
              </a>
            </div>
          </div>
        </div>
      </div>

      {/* Main Header - compact */}
      <div className="header-container container">
        <div className="header-left">
          <Link href="/" aria-label={`${config.logo.text} ${config.logo.subtext} Home`}>
            <svg width="180" height="28" viewBox="0 0 180 28" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
              <text x="0" y="21" fontFamily="Jost, Arial, sans-serif" fontSize="22" fontWeight="700" fill={config.logo.color}>{config.logo.text}</text>
              <text x={config.logo.text.length * 13} y="21" fontFamily="Jost, Arial, sans-serif" fontSize="10" fontWeight="500" fill={config.logo.subtextColor} letterSpacing="0.5">{config.logo.subtext}</text>
            </svg>
          </Link>
        </div>

        <nav className={`header-nav ${mobileMenuOpen ? 'open' : ''}`} role="navigation" aria-label="Main navigation">
          <ul>
            {config.navigation.map((item) => (
              <li key={item.label}>
                <Link
                  href={item.href}
                  className="header-main-nav"
                  onClick={(e) => handleExternalLink(item.href, item.external, item.onClick)}
                >
                  {item.label}
                </Link>
              </li>
            ))}
          </ul>
        </nav>

        <div className="header-right">
          <div className="header-buttons">
            {config.ctaButtons.map((btn, index) => (
              <Link
                key={index}
                href={btn.href}
                className={`cmp-button ${btn.variant === 'primary' ? 'blue-solid' : 'white-solid'}`}
                onClick={(e) => handleExternalLink(btn.href, btn.external)}
              >
                {btn.label}
              </Link>
            ))}
          </div>
          <button
            className="hamburger-menu"
            onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            aria-expanded={mobileMenuOpen}
            aria-label={mobileMenuOpen ? 'Close menu' : 'Open menu'}
            aria-controls="mobile-nav"
          >
            <span></span>
            <span></span>
            <span></span>
          </button>
        </div>
      </div>

      {/* Mobile Navigation */}
      <div
        id="mobile-nav"
        className={`header-mobile-nav ${mobileMenuOpen ? 'open' : ''}`}
        role="navigation"
        aria-label="Mobile navigation"
      >
        <div className="header-mnav-links">
          <div className="cmp-meganav-tabs">
            <div className="cmp-meganav-tabs_buttons">
              {config.navigation.map((item) => (
                <button
                  key={item.label}
                  className="cmp-meganav-tab-link"
                  onClick={() => handleExternalLink(item.href, item.external, item.onClick)}
                >
                  {item.label}
                </button>
              ))}
            </div>
          </div>
        </div>
        <div className="header-mnav-buttons">
          <div className="header-buttons" style={{ flexDirection: 'column', width: '100%' }}>
            {config.ctaButtons.map((btn, index) => (
              <Link
                key={index}
                href={btn.href}
                className={`cmp-button ${btn.variant === 'primary' ? 'blue-solid' : 'dark-blue-border'}`}
                style={{ width: '100%' }}
                onClick={(e) => handleExternalLink(btn.href, btn.external)}
              >
                {btn.label}
              </Link>
            ))}
          </div>
        </div>
      </div>

      <div
        className={`mobile-nav-overlay ${mobileMenuOpen ? 'visible' : ''}`}
        onClick={() => setMobileMenuOpen(false)}
        aria-hidden="true"
      ></div>
    </header>
  );
}