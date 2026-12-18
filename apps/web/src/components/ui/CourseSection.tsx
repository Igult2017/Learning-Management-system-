'use client';

import CourseCard from './CourseCard';
import { defaultSiteContent } from '@/config/siteContent';

type CourseSectionConfig = typeof defaultSiteContent.courseSections[0];

interface CourseSectionProps {
  config?: CourseSectionConfig;
}

export default function CourseSection({ config }: CourseSectionProps) {
  if (!config) return null;
  
  return (
    <section className="course-section" aria-labelledby={config.id} id={config.id}>
      <div className="section-header">
        <h2 id={config.id} className="font-size-large futura-heavy">
          {config.title}
        </h2>
        <p className="futura-book">{config.subtitle}</p>
      </div>
      <div className="course-grid" role="list">
        {config.courses.map((course) => (
          <CourseCard key={course.id} course={course} />
        ))}
      </div>
    </section>
  );
}