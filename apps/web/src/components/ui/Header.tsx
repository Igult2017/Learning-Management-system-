'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

export default function Header() {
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

  const navItems = [
    { label: 'Courses', href: '#' },
    { label: 'Programs', href: '#' },
    { label: 'Admissions', href: '#' },
    { label: 'Tuition & Financial Aid', href: '#' },
    { label: 'About', href: '#' },
    { label: 'Canvas', href: '#', onClick: (e: React.MouseEvent) => { e.preventDefault(); window.location.href = 'https://canvas.intls.edu'; } }
  ];

  return (
    <header className={`header has-utility ${utilityHidden ? 'utility-hidden' : ''} ${scrolled ? 'scrolled' : ''}`}>
      <div className="cmp-header__utility">
        <div className="container utility-inner">
          <div className="utility-left">
            <div className="cmp-header__phone">
              <span className="cmp-header__phone-icon" aria-hidden="true"></span>
              <a href="tel:18774357948">1-877-435-7948</a>
            </div>
            <nav className="canvas-links" aria-label="Canvas links">
              <a href="https://canvas.intls.edu/login" target="_blank" rel="noopener noreferrer">Canvas Sign In</a>
              <span className="divider" aria-hidden="true">|</span>
              <a href="https://canvas.intls.edu/register" target="_blank" rel="noopener noreferrer">Canvas Sign Up</a>
            </nav>
          </div>
          <div className="search-box" role="search">
            <input 
              type="search" 
              placeholder="Search INTLS..." 
              aria-label="Search INTLS"
              autoComplete="off"
            />
          </div>
          <div className="utility-right">
            <div className="cmp-header__login">
              <div className="cmp-header__login-icon-container">
                <span className="cmp-header__login-icon" aria-hidden="true"></span>
              </div>
              <a className="cmp-header__login-link" href="https://my.intls.edu" target="_blank" rel="noopener noreferrer">Student Login</a>
            </div>
          </div>
        </div>
      </div>

      <div className="header-container container">
        <div className="header-left">
          <Link href="/" aria-label="INTLS Institution Home">
            <svg width="280" height="30" viewBox="0 0 280 30" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
              <text x="0" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="24" fontWeight="700" fill="#001731">INTLS</text>
              <text x="65" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="11" fontWeight="500" fill="#0070f0" letterSpacing="0.5">Institution</text>
            </svg>
          </Link>
        </div>

        <nav className={`header-nav ${mobileMenuOpen ? 'open' : ''}`} role="navigation" aria-label="Main navigation">
          <ul>
            {navItems.map((item) => (
              <li key={item.label}>
                <Link 
                  href={item.href} 
                  className="header-main-nav"
                  onClick={item.onClick}
                >
                  {item.label}
                </Link>
              </li>
            ))}
          </ul>
        </nav>

        <div className="header-right">
          <div className="header-buttons">
            <Link href="#" className="cmp-button white-solid">Request Info</Link>
            <Link href="#" className="cmp-button blue-solid">Apply Now</Link>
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

      <div 
        id="mobile-nav" 
        className={`header-mobile-nav ${mobileMenuOpen ? 'open' : ''}`}
        role="navigation" 
        aria-label="Mobile navigation"
      >
        <div className="header-mnav-links">
          <div className="cmp-meganav-tabs">
            <div className="cmp-meganav-tabs_buttons">
              {navItems.map((item) => (
                <button 
                  key={item.label}
                  className="cmp-meganav-tab-link"
                  onClick={item.onClick || (() => window.location.href = item.href)}
                >
                  {item.label}
                </button>
              ))}
            </div>
          </div>
          <div className="header-mnav-buttons">
            <div className="header-buttons" style={{ flexDirection: 'column', width: '100%' }}>
              <Link href="#" className="cmp-button blue-solid" style={{ width: '100%' }}>Apply Now</Link>
              <Link href="#" className="cmp-button dark-blue-border" style={{ width: '100%' }}>Request Info</Link>
            </div>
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