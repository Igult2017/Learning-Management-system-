import { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { getCourse, CourseData } from "@/lib/api";

interface CourseDetailPageProps {
  params: Promise<{ id: string }>;
}

export async function generateMetadata({ params }: CourseDetailPageProps): Promise<Metadata> {
  const { id } = await params;
  try {
    const { data: course } = await getCourse(id);
    return {
      title: `${course.title} (${course.code}) | College LMS`,
      description: course.description || `Learn about ${course.title} - ${course.credits} credits`,
    };
  } catch {
    return { title: "Course Not Found | College LMS" };
  }
}

export default async function CourseDetailPage({ params }: CourseDetailPageProps) {
  const { id } = await params;

  let course: CourseData;
  try {
    const res = await getCourse(id);
    course = res.data;
  } catch {
    notFound();
  }

  return (
    <div className="course-detail-page">
      <header className="course-detail-hero">
        <div className="container">
          <nav className="breadcrumb" aria-label="Breadcrumb">
            <ol>
              <li><Link href="/">Home</Link></li>
              <li><Link href="/courses">Courses</Link></li>
              <li aria-current="page">{course.title}</li>
            </ol>
          </nav>
          <div className="course-hero-content">
            <div className="course-hero-info">
              <span className="course-code-badge">{course.code}</span>
              <h1>{course.title}</h1>
              <p className="course-description">{course.description || "No description available."}</p>
              <div className="course-hero-meta">
                <span className="meta-item">📚 {course.credits} Credits</span>
                <span className="meta-item">📊 {course.status}</span>
                {course.studentCount && <span className="meta-item">👥 {course.studentCount} Students</span>}
                {course.assignmentCount && <span className="meta-item">📝 {course.assignmentCount} Assignments</span>}
                {course.discussionCount && <span className="meta-item">💬 {course.discussionCount} Discussions</span>}
              </div>
            </div>
          </div>
        </div>
      </header>

      <main className="course-detail-main container">
        <div className="course-detail-grid">
          <div className="course-main-content">
            <section className="course-section">
              <h2>About This Course</h2>
              <div className="course-content" dangerouslySetInnerHTML={{ __html: course.course_book || course.syllabus || course.course_outline || course.description || "<p>Course details will be available soon.</p>" }} />
            </section>

            {course.requirements && (
              <section className="course-section">
                <h2>Requirements</h2>
                <div className="course-content" dangerouslySetInnerHTML={{ __html: course.requirements }} />
              </section>
            )}

            {course.pass_points && (
              <section className="course-section">
                <h2>Grading</h2>
                <p>Passing score: {course.pass_points}%</p>
              </section>
            )}
          </div>

          <aside className="course-sidebar">
            <div className="sidebar-card">
              <h3>Course Information</h3>
              <dl className="course-info-list">
                <dt>Course Code</dt>
                <dd>{course.code}</dt>
                <dt>Credits</dt>
                <dd>{course.credits}</dt>
                <dt>Status</dt>
                <dd><span className={`status-badge ${course.status.toLowerCase()}`}>{course.status}</span></dd>
                <dt>Type</dt>
                <dd>{course.course_type}</dt>
                {course.course_level && (
                  <>
                    <dt>Level</dt>
                    <dd>{course.course_level}</dd>
                  </>
                )}
                {course.program_id && (
                  <>
                    <dt>Program</dt>
                    <dd>{course.program_id}</dd>
                  </>
                )}
              </dl>
            </div>

            <div className="sidebar-card">
              <h3>Course Materials</h3>
              {course.materials && course.materials.length > 0 ? (
                <ul className="materials-list">
                  {course.materials.map((material: string, i: number) => (
                    <li key={i}>{material}</li>
                  ))}
                </ul>
              ) : (
                <p className="text-muted">Materials will be provided by the instructor.</p>
              )}
            </div>

            <div className="sidebar-card cta-card">
              <h3>Ready to Enroll?</h3>
              <p>Join this course and start learning today.</p>
              <Link href="/auth/signup" className="btn btn-primary btn-full">Enroll Now</Link>
            </div>
          </aside>
        </div>
      </main>
    </div>
  );
}