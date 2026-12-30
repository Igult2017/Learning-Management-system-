// Site Content Configuration
// This file can be replaced by admin-managed content from CMS/API

export interface NavItem {
  label: string;
  href: string;
  external?: boolean;
  onClick?: string;
}

export interface UtilityLink {
  label: string;
  href: string;
  external?: boolean;
}

export interface HeaderConfig {
  logo: {
    text: string;
    subtext: string;
    color: string;
    subtextColor: string;
  };
  utilityBar: {
    phone: string;
    phoneLabel: string;
    canvasLinks: UtilityLink[];
    searchPlaceholder: string;
    loginLink: UtilityLink;
  };
  navigation: NavItem[];
  ctaButtons: NavItem[];
}

export interface FooterLink {
  label: string;
  href: string;
}

export interface FooterColumn {
  title: string;
  links: FooterLink[];
}

export interface FooterConfig {
  brand: {
    logo: {
      text: string;
      subtext: string;
    };
    description: string;
    socialIcons: Array<{ name: string; href: string; path: string }>;
  };
  columns: FooterColumn[];
  bottomLinks: FooterLink[];
  copyright: string;
}

export interface HeroConfig {
  title: string;
  subtitle: string;
  backgroundImage: string;
  ctaButtons: Array<{
    label: string;
    href: string;
    variant: 'primary' | 'secondary';
  }>;
}

export interface CourseCardData {
  id: number;
  code: string;
  term: string;
  title: string;
  description: string;
  image: string;
  meta: string[];
  href: string;
}

export interface CourseSectionConfig {
  id: string;
  title: string;
  subtitle: string;
  courses: CourseCardData[];
}

export interface SiteContent {
  header: HeaderConfig;
  footer: FooterConfig;
  hero: HeroConfig;
  courseSections: CourseSectionConfig[];
}

// Default content - can be overridden by admin via CMS
export const defaultSiteContent: SiteContent = {
  header: {
    logo: {
      text: 'INTLS',
      subtext: 'Institution',
      color: '#001731',
      subtextColor: '#0070f0',
    },
    utilityBar: {
      phone: '1-877-435-7948',
      phoneLabel: 'Call Us',
      canvasLinks: [
        { label: 'Canvas Sign In', href: 'https://canvas.intls.edu/login', external: true },
        { label: 'Canvas Sign Up', href: 'https://canvas.intls.edu/register', external: true },
      ],
      searchPlaceholder: 'Search INTLS...',
      loginLink: { label: 'Student Login', href: 'https://my.intls.edu', external: true },
    },
    navigation: [
      { label: 'Courses', href: '/courses' },
      { label: 'Blog', href: '/blog' },
      { label: 'Announcements', href: '/announcements' },
      { label: 'Programs', href: '/programs' },
      { label: 'Admissions', href: '/admissions' },
      { label: 'Tuition & Financial Aid', href: '/tuition' },
      { label: 'About', href: '/about' },
      { label: 'Canvas', href: 'https://canvas.intls.edu', external: true },
    ],
    ctaButtons: [
      { label: 'Request Info', href: '/request-info', variant: 'outline' },
      { label: 'Apply Now', href: '/apply', variant: 'primary' },
    ],
  },
  footer: {
    brand: {
      logo: {
        text: 'INTLS',
        subtext: 'Institution',
      },
      description: 'INTLS Institution is an accredited, nonprofit online university offering flexible, competency-based degree programs for working adults.',
      socialIcons: [
        { name: 'Facebook', href: '#', path: 'M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z' },
        { name: 'Twitter', href: '#', path: 'M23 3a10.9 10.9 0 0 1-3.14 1.53 4.48 4.48 0 0 0-7.86 3v1A10.66 10.66 0 0 1 3 4s-4 9 5 13a11.64 11.64 0 0 1-7 2c9 5 20 0 20-11.5a4.5 4.5 0 0 0-.08-.83A7.72 7.72 0 0 0 23 3z' },
        { name: 'LinkedIn', href: '#', path: 'M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6zM2 9h4v12H2zM4 6a2 2 0 1 0 0-4 2 2 0 0 0 0 4z' },
        { name: 'YouTube', href: '#', path: 'M22.54 6.42a2.78 2.78 0 0 0-1.94-2C18.88 4 12 4 12 4s-6.88 0-8.6.46a2.78 2.78 0 0 0-1.94 2A29 29 0 0 0 1 11.75a29 29 0 0 0 .46 5.33A2.78 2.78 0 0 0 3.4 19c1.72.46 8.6.46 8.6.46s6.88 0 8.6-.46a2.78 2.78 0 0 0 1.94-2 29 29 0 0 0 .46-5.25 29 29 0 0 0-.46-5.33zM15 13a3 3 0 1 1-6 0 3 3 0 0 1 6 0z' },
        { name: 'Instagram', href: '#', path: 'M21 2H3c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 16H3V4h18v14z' },
      ],
    },
    columns: [
      {
        title: 'Courses',
        links: [
          { label: 'Browse All Courses', href: '/courses' },
          { label: 'Single Courses', href: '/courses' },
          { label: 'Certificate Programs', href: '/courses?category=certificate' },
          { label: 'Course Catalog', href: '/courses' },
        ],
      },
      {
        title: 'Resources',
        links: [
          { label: 'Blog', href: '/blog' },
          { label: 'Announcements', href: '/announcements' },
          { label: 'Academic Calendar', href: '/calendar' },
          { label: 'Library', href: '/library' },
        ],
      },
      {
        title: 'Admissions',
        links: [
          { label: 'Requirements', href: '/admissions/requirements' },
          { label: 'Transfer Credits', href: '/admissions/transcripts' },
          { label: 'Enrollment Process', href: '/admissions/process' },
          { label: 'FAQ', href: '/admissions/faq' },
        ],
      },
      {
        title: 'Tuition & Aid',
        links: [
          { label: 'Tuition & Fees', href: '/tuition' },
          { label: 'Scholarships', href: '/tuition/scholarships' },
          { label: 'Financial Aid', href: '/tuition/aid' },
          { label: 'Military Benefits', href: '/tuition/military' },
        ],
      },
      {
        title: 'About INTLS',
        links: [
          { label: 'Our Story', href: '/about' },
          { label: 'Leadership', href: '/about/leadership' },
          { label: 'Newsroom', href: '/blog?category=news' },
          { label: 'Careers', href: '/careers' },
        ],
      },
    ],
    bottomLinks: [
      { label: 'Privacy Policy', href: '/privacy' },
      { label: 'Terms of Use', href: '/terms' },
      { label: 'Accessibility', href: '/accessibility' },
      { label: 'Sitemap', href: '/sitemap' },
      { label: 'Consumer Information', href: '/consumer-info' },
    ],
    copyright: '© 2025 INTLS Institution. All rights reserved.',
  },
  hero: {
    title: 'Single Courses for Career Advancement',
    subtitle: 'Take individual courses from INTLS\'s accredited degree programs. No application required. Start any month. Finish at your pace.',
    backgroundImage: 'https://www.wgu.edu/content/dam/wgu-65-assets/web-sites/academy/FY26-academy-courses-header-1440x520.jpg',
    ctaButtons: [
      { label: 'Browse Courses', href: '/courses', variant: 'primary' },
      { label: 'Read Our Blog', href: '/blog', variant: 'secondary' },
    ],
  },
  courseSections: [
    {
      id: 'featured-courses',
      title: 'Featured Single Courses',
      subtitle: 'Explore individual courses from INTLS\'s accredited degree programs. No application required.',
      courses: [
        {
          id: 1,
          code: 'CS 101',
          term: 'Fall 2025',
          title: 'Introduction to Computer Science',
          description: 'Learn core programming concepts including variables, control structures, functions, and object-oriented programming fundamentals.',
          image: 'https://www.wgu.edu/content/dam/wgu-65-assets/web-sites/academy/FY26-academy-courses-header-1440x520.jpg',
          meta: ['Self-paced', '8 weeks', '3 credits'],
          href: '/courses/cs101',
        },
        {
          id: 2,
          code: 'MATH 201',
          term: 'Fall 2025',
          title: 'Calculus II',
          description: 'Master integration techniques, sequences and series, parametric equations, and polar coordinates.',
          image: 'https://picsum.photos/seed/mathematics/680/360.jpg',
          meta: ['Self-paced', '12 weeks', '4 credits'],
          href: '/courses/math201',
        },
        {
          id: 3,
          code: 'ENG 102',
          term: 'Fall 2025',
          title: 'Academic Writing & Research',
          description: 'Develop advanced writing skills for academic contexts including research methods, citation, and argumentation.',
          image: 'https://picsum.photos/seed/writing/680/360.jpg',
          meta: ['Self-paced', '10 weeks', '3 credits'],
          href: '/courses/eng102',
        },
        {
          id: 4,
          code: 'PHYS 150',
          term: 'Fall 2025',
          title: 'Physics for Scientists & Engineers',
          description: 'Classical mechanics, thermodynamics, waves, and electromagnetism with calculus-based problem solving.',
          image: 'https://picsum.photos/seed/physics/680/360.jpg',
          meta: ['Self-paced', '12 weeks', '4 credits'],
          href: '/courses/phys150',
        },
      ],
    },
    {
      id: 'degree-programs',
      title: 'Degree Programs',
      subtitle: 'Choose from accredited bachelor\'s and master\'s programs designed for working professionals.',
      courses: [
        {
          id: 5,
          code: 'BS',
          term: '4 Years',
          title: 'Computer Science',
          description: 'Software development, algorithms, AI, and cybersecurity.',
          image: 'https://picsum.photos/seed/computer-science-degree/680/360.jpg',
          meta: ['Curriculum', 'Careers', 'Apply'],
          href: '/programs/computer-science',
        },
        {
          id: 6,
          code: 'BS',
          term: '4 Years',
          title: 'Business Administration',
          description: 'Management, finance, marketing, and entrepreneurship.',
          image: 'https://picsum.photos/seed/business-administration/680/360.jpg',
          meta: ['Curriculum', 'Careers', 'Apply'],
          href: '/programs/business',
        },
        {
          id: 7,
          code: 'MS',
          term: '2 Years',
          title: 'Data Science',
          description: 'Machine learning, statistics, big data, and visualization.',
          image: 'https://picsum.photos/seed/data-science/680/360.jpg',
          meta: ['Curriculum', 'Careers', 'Apply'],
          href: '/programs/data-science',
        },
        {
          id: 8,
          code: 'BSN',
          term: '3 Years',
          title: 'Nursing (RN to BSN)',
          description: 'Evidence-based practice, leadership, and community health.',
          image: 'https://picsum.photos/seed/nursing/680/360.jpg',
          meta: ['Curriculum', 'Careers', 'Apply'],
          href: '/programs/nursing',
        },
      ],
    },
    {
      id: 'admissions',
      title: 'Admissions Made Simple',
      subtitle: 'No SAT/ACT required. No application fees. Start any month with our rolling admissions.',
      courses: [
        {
          id: 9,
          code: 'STEP 1',
          term: 'Apply',
          title: 'Apply Online',
          description: 'Complete our streamlined application in under 15 minutes. No essays required.',
          image: 'https://picsum.photos/seed/application/680/360.jpg',
          meta: [],
          href: '/admissions/apply',
        },
        {
          id: 10,
          code: 'STEP 2',
          term: 'Transcripts',
          title: 'Submit Transcripts',
          description: 'Send official transcripts from previous institutions. We evaluate transfer credits automatically.',
          image: 'https://picsum.photos/seed/transcripts/680/360.jpg',
          meta: [],
          href: '/admissions/transcripts',
        },
        {
          id: 11,
          code: 'STEP 3',
          term: 'Start',
          title: 'Start Learning',
          description: 'Begin your first course the next month. No waiting for semester start dates.',
          image: 'https://picsum.photos/seed/learning/680/360.jpg',
          meta: [],
          href: '/admissions/start',
        },
      ],
    },
    {
      id: 'about',
      title: 'About INTLS Institution',
      subtitle: 'We\'re an accredited, nonprofit online university offering flexible, competency-based education.',
      courses: [
        {
          id: 12,
          code: 'VALUE 1',
          term: 'Mission',
          title: 'Accredited & Nonprofit',
          description: 'Regionally accredited with no shareholders - our focus is student success.',
          image: 'https://picsum.photos/seed/accreditation/680/360.jpg',
          meta: [],
          href: '/about/mission',
        },
        {
          id: 13,
          code: 'VALUE 2',
          term: 'Method',
          title: 'Competency-Based',
          description: 'Advance by demonstrating mastery, not seat time. Graduate faster.',
          image: 'https://picsum.photos/seed/competency-based/680/360.jpg',
          meta: [],
          href: '/about/competency-based',
        },
        {
          id: 14,
          code: 'VALUE 3',
          term: 'Cost',
          title: 'Affordable Tuition',
          description: 'Flat-rate tuition per term. No hidden fees. Financial aid available.',
          image: 'https://picsum.photos/seed/affordable/680/360.jpg',
          meta: [],
          href: '/about/tuition',
        },
      ],
    },
  ],
};

// Content loader - in production, this would fetch from API/CMS
export async function getSiteContent(): Promise<SiteContent> {
  // TODO: Replace with API call to fetch admin-configured content
  // const response = await fetch('/api/cms/content');
  // return response.json();
  
  return defaultSiteContent;
}