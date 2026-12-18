'use client';

import { defaultSiteContent } from '@/config/siteContent';

type HeroConfig = typeof defaultSiteContent.hero;

interface HeroProps {
  config?: HeroConfig;
}

export default function Hero({ config = defaultSiteContent.hero }: HeroProps) {
  return (
    <section className="hero" aria-labelledby="hero-title" style={{ '--hero-bg-image': `url('${config.backgroundImage}')` }}>
      <div className="hero-inner">
        <h1 id="hero-title" className="font-size-xlarge futura-heavy">
          {config.title}
        </h1>
        <p className="futura-light">
          {config.subtitle}
        </p>
        <div className="hero-buttons">
          {config.ctaButtons.map((btn, index) => (
            <a
              key={index}
              href={btn.href}
              className={`cmp-button ${btn.variant === 'primary' ? 'blue-solid' : 'white-solid'} futura-heavy`}
            >
              {btn.label}
            </a>
          ))}
        </div>
      </div>
    </section>
  );
}