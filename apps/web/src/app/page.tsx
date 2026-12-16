import Header from '@/components/ui/Header';
import Hero from '@/components/ui/Hero';
import CourseSection from '@/components/ui/CourseSection';
import Footer from '@/components/ui/Footer';

const courses = [
  {
    id: 1,
    code: 'CS 101',
    term: 'Fall 2025',
    title: 'Introduction to Computer Science',
    description: 'Learn core programming concepts including variables, control structures, functions, and object-oriented programming fundamentals.',
    image: 'https://www.wgu.edu/content/dam/wgu-65-assets/web-sites/academy/FY26-academy-courses-header-1440x520.jpg',
    meta: ['Self-paced', '8 weeks', '3 credits']
  },
  {
    id: 2,
    code: 'MATH 201',
    term: 'Fall 2025',
    title: 'Calculus II',
    description: 'Master integration techniques, sequences and series, parametric equations, and polar coordinates.',
    image: 'https://picsum.photos/seed/mathematics/680/360.jpg',
    meta: ['Self-paced', '12 weeks', '4 credits']
  },
  {
    id: 3,
    code: 'ENG 102',
    term: 'Fall 2025',
    title: 'Academic Writing & Research',
    description: 'Develop advanced writing skills for academic contexts including research methods, citation, and argumentation.',
    image: 'https://picsum.photos/seed/writing/680/360.jpg',
    meta: ['Self-paced', '10 weeks', '3 credits']
  },
  {
    id: 4,
    code: 'PHYS 150',
    term: 'Fall 2025',
    title: 'Physics for Scientists & Engineers',
    description: 'Classical mechanics, thermodynamics, waves, and electromagnetism with calculus-based problem solving.',
    image: 'https://picsum.photos/seed/physics/680/360.jpg',
    meta: ['Self-paced', '12 weeks', '4 credits']
  }
];

const programs = [
  {
    id: 5,
    code: 'BS',
    term: '4 Years',
    title: 'Computer Science',
    description: 'Software development, algorithms, AI, and cybersecurity.',
    image: 'https://picsum.photos/seed/computer-science-degree/680/360.jpg',
    meta: ['Curriculum', 'Careers', 'Apply']
  },
  {
    id: 6,
    code: 'BS',
    term: '4 Years',
    title: 'Business Administration',
    description: 'Management, finance, marketing, and entrepreneurship.',
    image: 'https://picsum.photos/seed/business-administration/680/360.jpg',
    meta: ['Curriculum', 'Careers', 'Apply']
  },
  {
    id: 7,
    code: 'MS',
    term: '2 Years',
    title: 'Data Science',
    description: 'Machine learning, statistics, big data, and visualization.',
    image: 'https://picsum.photos/seed/data-science/680/360.jpg',
    meta: ['Curriculum', 'Careers', 'Apply']
  },
  {
    id: 8,
    code: 'BSN',
    term: '3 Years',
    title: 'Nursing (RN to BSN)',
    description: 'Evidence-based practice, leadership, and community health.',
    image: 'https://picsum.photos/seed/nursing/680/360.jpg',
    meta: ['Curriculum', 'Careers', 'Apply']
  }
];

const admissionsSteps = [
  {
    id: 9,
    code: 'STEP 1',
    term: 'Apply',
    title: 'Apply Online',
    description: 'Complete our streamlined application in under 15 minutes. No essays required.',
    image: 'https://picsum.photos/seed/application/680/360.jpg',
    meta: []
  },
  {
    id: 10,
    code: 'STEP 2',
    term: 'Transcripts',
    title: 'Submit Transcripts',
    description: 'Send official transcripts from previous institutions. We evaluate transfer credits automatically.',
    image: 'https://picsum.photos/seed/transcripts/680/360.jpg',
    meta: []
  },
  {
    id: 11,
    code: 'STEP 3',
    term: 'Start',
    title: 'Start Learning',
    description: 'Begin your first course the next month. No waiting for semester start dates.',
    image: 'https://picsum.photos/seed/learning/680/360.jpg',
    meta: []
  }
];

const aboutItems = [
  {
    id: 12,
    code: 'VALUE 1',
    term: 'Mission',
    title: 'Accredited & Nonprofit',
    description: 'Regionally accredited with no shareholders - our focus is student success.',
    image: 'https://picsum.photos/seed/accreditation/680/360.jpg',
    meta: []
  },
  {
    id: 13,
    code: 'VALUE 2',
    term: 'Method',
    title: 'Competency-Based',
    description: 'Advance by demonstrating mastery, not seat time. Graduate faster.',
    image: 'https://picsum.photos/seed/competency-based/680/360.jpg',
    meta: []
  },
  {
    id: 14,
    code: 'VALUE 3',
    term: 'Cost',
    title: 'Affordable Tuition',
    description: 'Flat-rate tuition per term. No hidden fees. Financial aid available.',
    image: 'https://picsum.photos/seed/affordable/680/360.jpg',
    meta: []
  }
];

export default function HomePage() {
  return (
    <>
      <Header />
      <main>
        <Hero />
        <CourseSection 
          title="Featured Single Courses"
          subtitle="Explore individual courses from INTLS's accredited degree programs. No application required."
          courses={courses}
        />
        <CourseSection 
          title="Degree Programs"
          subtitle="Choose from accredited bachelor's and master's programs designed for working professionals."
          courses={programs}
        />
        <CourseSection 
          title="Admissions Made Simple"
          subtitle="No SAT/ACT required. No application fees. Start any month with our rolling admissions."
          courses={admissionsSteps}
        />
        <CourseSection 
          title="About INTLS Institution"
          subtitle="We're an accredited, nonprofit online university offering flexible, competency-based education."
          courses={aboutItems}
        />
      </main>
      <Footer />
    </>
  );
}