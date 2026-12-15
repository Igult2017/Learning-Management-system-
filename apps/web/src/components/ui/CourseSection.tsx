'use client';

import CourseCard from './CourseCard';

interface CourseSectionProps {
  title: string;
  subtitle: string;
  courses: Array<{
    id: number;
    code: string;
    term: string;
    title: string;
    description: string;
    image: string;
    meta: string[];
  }>;
}

export default function CourseSection({ title, subtitle, courses }: CourseSectionProps) {
  const sectionId = title.toLowerCase().replace(/\s+/g, '-');
  
  return (
    <section className="course-section" aria-labelledby={sectionId} id={sectionId}>
      <div className="section-header">
        <h2 id={sectionId} className="font-size-large futura-heavy">
          {title}
        </h2>
        <p className="futura-book">{subtitle}</p>
      </div>
      <div className="course-grid" role="list">
        {courses.map((course) => (
          <CourseCard key={course.id} course={course} />
        ))}
      </div>
    </section>
  );
}