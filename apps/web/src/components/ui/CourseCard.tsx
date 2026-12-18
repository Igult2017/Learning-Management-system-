'use client';

import { defaultSiteContent } from '@/config/siteContent';

type CourseCardData = typeof defaultSiteContent.courseSections[0].courses[0];

interface CourseCardProps {
  course: CourseCardData;
}

export default function CourseCard({ course }: CourseCardProps) {
  const isSvg = course.image.endsWith('.svg');
  
  return (
    <article className="course-card" role="listitem">
      <div className="course-card-image-wrapper">
        {isSvg ? (
          <img 
            src={course.image} 
            alt="" 
            className="course-card-image course-card-image--svg" 
            loading="lazy"
          />
        ) : (
          <img 
            src={course.image} 
            alt="" 
            className="course-card-image" 
            loading="lazy"
          />
        )}
      </div>
      <div className="course-card-content">
        <div className="course-card-meta">
          <span className="course-card-category futura-medium">{course.code}</span>
          <span className="course-term">{course.term}</span>
        </div>
        <h3 className="course-card-title futura-heavy">{course.title}</h3>
        <p className="course-card-description futura-book">{course.description}</p>
        <div className="course-card-meta futura-book">
          {course.meta.map((item, index) => (
            <span key={index}>
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                <circle cx="12" cy="12" r="10"/>
                <polyline points="12 6 12 12 16 14"/>
              </svg>
              {item}
            </span>
          ))}
        </div>
        <a href={course.href} className="cmp-button blue-solid futura-heavy" style={{ width: '100%', marginTop: '16px', display: 'flex', justifyContent: 'center' }}>
          View Course Details
        </a>
      </div>
    </article>
  );
}