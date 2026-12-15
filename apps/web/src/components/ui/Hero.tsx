'use client';

export default function Hero() {
  return (
    <section className="hero" aria-labelledby="hero-title">
      <div className="hero-inner">
        <h1 id="hero-title" className="font-size-xlarge futura-heavy">
          Single Courses for Career Advancement
        </h1>
        <p className="futura-light">
          Take individual courses from INTLS's accredited degree programs. No application required. Start any month. Finish at your pace.
        </p>
        <div className="hero-buttons">
          <a href="#featured-courses" className="cmp-button blue-solid futura-heavy">
            Browse All Courses
          </a>
          <a href="#" className="cmp-button white-solid futura-heavy">
            How It Works
          </a>
        </div>
      </div>
    </section>
  );
}