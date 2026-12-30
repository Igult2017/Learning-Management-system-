import { Metadata } from "next";
import Link from "next/link";
import { listCourses, CourseData } from "@/lib/api";

export const metadata: Metadata = {
  title: "Courses | College LMS",
  description: "Browse our comprehensive catalog of courses across all disciplines.",
};

interface CoursesPageProps {
  searchParams: Promise<{ page?: string; category?: string; search?: string }>;
}

async function getCourses(page: number, params: { category?: string; search?: string }) {
  const res = await listCourses(page, 12);
  let courses = res.data;
  
  if (params.search) {
    courses = courses.filter((c: CourseData) =>
      c.title.toLowerCase().includes(params.search!.toLowerCase()) ||
      c.code.toLowerCase().includes(params.search!.toLowerCase()) ||
      c.description?.toLowerCase().includes(params.search!.toLowerCase())
    );
  }
  
  return { data: courses, total: courses.length, total_pages: Math.ceil(courses.length / 12) };
}

export default async function CoursesPage({ searchParams }: CoursesPageProps) {
  const params = await searchParams;
  const page = parseInt(params.page || "1", 10);
  const search = params.search || "";
  const category = params.category || "";
  const { data: courses, total, total_pages } = await getCourses(page, { search, category });

  return (
    <div className="courses-page">
      <section className="page-hero">
        <div className="container">
          <h1>Courses</h1>
          <p>Explore our comprehensive catalog of academic programs</p>
        </div>
      </section>

      <section className="courses-filters">
        <div className="container">
          <form method="GET" action="/courses" className="filters-form">
            <div className="filter-group">
              <input
                type="search"
                name="search"
                placeholder="Search courses..."
                value={search}
                className="filter-input"
              />
              <select name="category" className="filter-select" defaultValue={category}>
                <option value="">All Categories</option>
                <option value="computer-science">Computer Science</option>
                <option value="mathematics">Mathematics</option>
                <option value="engineering">Engineering</option>
                <option value="business">Business</option>
                <option value="arts">Arts & Humanities</option>
                <option value="science">Sciences</option>
              </select>
              <button type="submit" className="btn btn-primary">Filter</button>
              {(search || category) && (
                <Link href="/courses" className="btn btn-secondary">Clear</Link>
              )}
            </div>
          </form>
        </div>
      </section>

      <section className="courses-grid-section">
        <div className="container">
          {courses.length === 0 ? (
            <div className="empty-state">
              <h2>No courses found</h2>
              <p>{search || category ? "Try adjusting your filters." : "Check back soon for new courses."}</p>
            </div>
          ) : (
            <>
              <div className="courses-grid">
                {courses.map((course: CourseData) => (
                  <article key={course.id} className="course-card">
                    <div className="course-card-header">
                      <span className="course-code">{course.code}</span>
                      <span className={`course-status ${course.status.toLowerCase()}`}>{course.status}</span>
                    </div>
                    <div className="course-card-content">
                      <h3 className="course-title">
                        <Link href={`/courses/${course.id}`}>{course.title}</Link>
                      </h3>
                      {course.description && (
                        <p className="course-description">{course.description}</p>
                      )}
                      <div className="course-meta">
                        <span className="meta-item">📚 {course.credits} Credits</span>
                        {course.studentCount && <span className="meta-item">👥 {course.studentCount} Students</span>}
                        {course.assignmentCount && <span className="meta-item">📝 {course.assignmentCount} Assignments</span>}
                      </div>
                    </div>
                    <div className="course-card-footer">
                      <Link href={`/courses/${course.id}`} className="btn btn-primary">View Details</Link>
                    </div>
                  </article>
                ))}
              </div>

              {total_pages > 1 && (
                <nav className="pagination" aria-label="Courses pagination">
                  <ul className="pagination-list">
                    {page > 1 && (
                      <li>
                        <Link href={`/courses?page=${page - 1}${search ? `&search=${encodeURIComponent(search)}` : ""}${category ? `&category=${encodeURIComponent(category)}` : ""}`} className="pagination-link">
                          Previous
                        </Link>
                      </li>
                    )}
                    {Array.from({ length: Math.min(total_pages, 5) }, (_, i) => {
                      let pageNum: number;
                      if (total_pages <= 5) {
                        pageNum = i + 1;
                      } else if (page <= 3) {
                        pageNum = i + 1;
                      } else if (page >= total_pages - 2) {
                        pageNum = total_pages - 4 + i;
                      } else {
                        pageNum = page - 2 + i;
                      }
                      return (
                        <li key={pageNum}>
                          <Link
                            href={`/courses?page=${pageNum}${search ? `&search=${encodeURIComponent(search)}` : ""}${category ? `&category=${encodeURIComponent(category)}` : ""}`}
                            className={`pagination-link ${page === pageNum ? "active" : ""}`}
                            aria-current={page === pageNum ? "page" : undefined}
                          >
                            {pageNum}
                          </Link>
                        </li>
                      );
                    })}
                    {page < total_pages && (
                      <li>
                        <Link href={`/courses?page=${page + 1}${search ? `&search=${encodeURIComponent(search)}` : ""}${category ? `&category=${encodeURIComponent(category)}` : ""}`} className="pagination-link">
                          Next
                        </Link>
                      </li>
                    )}
                  </ul>
                </nav>
              )}
            </>
          )}
        </div>
      </section>
    </div>
  );
}