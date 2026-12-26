import Header from '@/components/ui/Header';
import Hero from '@/components/ui/Hero';
import CourseSection from '@/components/ui/CourseSection';
import Footer from '@/components/ui/Footer';
import { defaultSiteContent } from '@/config/siteContent';
import { useEffect, useState } from 'react';

interface UpcomingClass {
  id: string;
  code: string;
  title: string;
  description: string;
  startDate: string;
  instructor: string;
  credits: number;
  seatsAvailable: number;
  totalSeats: number;
}

export default function HomePage() {
  const content = defaultSiteContent;
  const [upcomingClasses, setUpcomingClasses] = useState<UpcomingClass[]>([]);

  useEffect(() => {
    const mockClasses: UpcomingClass[] = [
      {
        id: 'cls-1',
        code: 'CS 101',
        title: 'Introduction to Computer Science',
        description: 'Learn core programming concepts including variables, control structures, functions, and object-oriented programming fundamentals.',
        startDate: '2025-01-15',
        instructor: 'Dr. Sarah Martinez',
        credits: 3,
        seatsAvailable: 12,
        totalSeats: 25,
      },
      {
        id: 'cls-2',
        code: 'MATH 201',
        title: 'Calculus II',
        description: 'Master integration techniques, sequences and series, parametric equations, and polar coordinates.',
        startDate: '2025-01-20',
        instructor: 'Prof. James Wilson',
        credits: 4,
        seatsAvailable: 8,
        totalSeats: 20,
      },
      {
        id: 'cls-3',
        code: 'ENG 102',
        title: 'Academic Writing & Research',
        description: 'Develop advanced writing skills for academic contexts including research methods, citation, and argumentation.',
        startDate: '2025-02-01',
        instructor: 'Dr. Emily Chen',
        credits: 3,
        seatsAvailable: 15,
        totalSeats: 30,
      },
      {
        id: 'cls-4',
        code: 'PHYS 150',
        title: 'Physics for Scientists & Engineers',
        description: 'Classical mechanics, thermodynamics, waves, and electromagnetism with calculus-based problem solving.',
        startDate: '2025-02-10',
        instructor: 'Prof. David Kim',
        credits: 4,
        seatsAvailable: 5,
        totalSeats: 25,
      },
    ];
    setUpcomingClasses(mockClasses);
  }, []);

  return (
    <>
      <Header config={content.header} />
      <main>
        <Hero config={content.hero} />
        {content.courseSections.map((section) => (
          <CourseSection key={section.id} config={section} />
        ))}
        <UpcomingClassesSection upcomingClasses={upcomingClasses} />
      </main>
      <Footer config={content.footer} />
    </>
  );
}

function UpcomingClassesSection({ upcomingClasses }: { upcomingClasses: UpcomingClass[] }) {
  return (
    <section className="py-20 bg-gray-50">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="text-center mb-12">
          <h2 className="text-3xl font-bold text-gray-900 mb-2">Upcoming Classes</h2>
          <p className="text-gray-600">
            Enroll in upcoming classes starting soon. Reserve your seat today.
          </p>
        </div>
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {upcomingClasses.map((cls) => (
            <div key={cls.id} className="bg-white rounded-xl shadow-sm border border-gray-200 overflow-hidden hover:shadow-md transition-shadow duration-200">
              <div className="p-6">
                <div className="flex justify-between items-start mb-3">
                  <h3 className="text-xl font-bold text-gray-900">{cls.title}</h3>
                  <span className="text-xs font-medium bg-gray-100 text-gray-700 px-2 py-1 rounded">
                    {cls.code}
                  </span>
                </div>
                <p className="text-gray-600 mb-4 line-clamp-2">{cls.description}</p>
                <div className="space-y-2">
                  <div className="flex items-center gap-2 text-sm text-gray-600">
                    <span>👨‍🏫</span>
                    <span>{cls.instructor}</span>
                  </div>
                  <div className="flex items-center gap-2 text-sm text-gray-600">
                    <span>📅</span>
                    <span>{new Date(cls.startDate).toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' })}</span>
                  </div>
                  <div className="flex items-center gap-2 text-sm text-gray-600">
                    <span>📊</span>
                    <span>{cls.seatsAvailable} of {cls.totalSeats} seats left</span>
                  </div>
                  <div className="flex items-center gap-2 text-sm text-gray-600">
                    <span>🎓</span>
                    <span>{cls.credits} credits</span>
                  </div>
                </div>
                <div className="mt-6 pt-4 border-t border-gray-100">
                  <button className="w-full btn-primary">
                    Enroll Now
                  </button>
                </div>
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
