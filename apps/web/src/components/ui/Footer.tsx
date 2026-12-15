'use client';

const footerColumns = [
  {
    title: 'Courses',
    links: [
      'Browse All Courses',
      'Single Courses',
      'Certificate Programs',
      'Course Catalog',
    ]
  },
  {
    title: 'Degrees',
    links: [
      'Bachelor\'s Degrees',
      'Master\'s Degrees',
      'By College',
      'Accreditation'
    ]
  },
  {
    title: 'Admissions',
    links: [
      'Requirements',
      'Transfer Credits',
      'Enrollment Process',
      'FAQ'
    ]
  },
  {
    title: 'Tuition & Aid',
    links: [
      'Tuition & Fees',
      'Scholarships',
      'Financial Aid',
      'Military Benefits'
    ]
  },
  {
    title: 'About INTLS',
    links: [
      'Our Story',
      'Leadership',
      'Newsroom',
      'Careers'
    ]
  }
];

const bottomLinks = [
  'Privacy Policy',
  'Terms of Use',
  'Accessibility',
  'Sitemap',
  'Consumer Information'
];

const socialIcons = [
  { name: 'Facebook', path: 'M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z' },
  { name: 'Twitter', path: 'M23 3a10.9 10.9 0 0 1-3.14 1.53 4.48 4.48 0 0 0-7.86 3v1A10.66 10.66 0 0 1 3 4s-4 9 5 13a11.64 11.64 0 0 1-7 2c9 5 20 0 20-11.5a4.5 4.5 0 0 0-.08-.83A7.72 7.72 0 0 0 23 3z' },
  { name: 'LinkedIn', path: 'M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6zM2 9h4v12H2zM4 6a2 2 0 1 0 0-4 2 2 0 0 0 0 4z' },
  { name: 'YouTube', path: 'M22.54 6.42a2.78 2.78 0 0 0-1.94-2C18.88 4 12 4 12 4s-6.88 0-8.6.46a2.78 2.78 0 0 0-1.94 2A29 29 0 0 0 1 11.75a29 29 0 0 0 .46 5.33A2.78 2.78 0 0 0 3.4 19c1.72.46 8.6.46 8.6.46s6.88 0 8.6-.46a2.78 2.78 0 0 0 1.94-2 29 29 0 0 0 .46-5.25 29 29 0 0 0-.46-5.33zM15 13a3 3 0 1 1-6 0 3 3 0 0 1 6 0z' },
  { name: 'Instagram', path: 'M21 2H3c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 16H3V4h18v14z' }
];

export default function Footer() {
  return (
    <footer className="footer" role="contentinfo">
      <div className="footer-grid">
        <div className="footer-brand">
          <svg className="footer-logo" viewBox="0 0 280 30" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
            <text x="0" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="24" fontWeight="700" fill="white">INTLS</text>
            <text x="65" y="22" fontFamily="Jost, Arial, sans-serif" fontSize="11" fontWeight="500" fill="#0070f0" letterSpacing="0.5">Institution</text>
          </svg>
          <p>
            INTLS Institution is an accredited, nonprofit online university offering flexible, competency-based degree programs for working adults.
          </p>
          <div className="footer-social">
            {socialIcons.map((icon) => (
              <a key={icon.name} href="#" aria-label={icon.name} style={{ color: 'white' }}>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  <path d={icon.path} />
                </svg>
              </a>
            ))}
          </div>
        </div>

        {footerColumns.map((column) => (
          <div key={column.title} className="footer-column">
            <h4>{column.title}</h4>
            <ul>
              {column.links.map((link) => (
                <li key={link}>
                  <a href="#">{link}</a>
                </li>
              ))}
            </ul>
          </div>
        ))}

      </div>

      <div className="footer-bottom">
        <p>&copy; 2025 INTLS Institution. All rights reserved.</p>
        <nav className="footer-bottom-links" aria-label="Legal links">
          {bottomLinks.map((link) => (
            <a key={link} href="#">{link}</a>
          ))}
        </nav>
      </div>
    </footer>
  );
}