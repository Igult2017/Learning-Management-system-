import { Metadata } from "next";
import Link from "next/link";
import { listAnnouncements, Announcement } from "@/lib/api";

export const metadata: Metadata = {
  title: "Announcements | College LMS",
  description: "Official announcements and updates from the college administration.",
};

interface AnnouncementsPageProps {
  searchParams: Promise<{ page?: string }>;
}

async function getAnnouncements(page: number) {
  const res = await listAnnouncements(page, 10);
  return res;
}

export default async function AnnouncementsPage({ searchParams }: AnnouncementsPageProps) {
  const params = await searchParams;
  const page = parseInt(params.page || "1", 10);
  const { data: announcements, total, total_pages } = await getAnnouncements(page);

  return (
    <div className="announcements-page">
      <section className="page-hero">
        <div className="container">
          <h1>Announcements</h1>
          <p>Official updates and important notices from the college administration</p>
        </div>
      </section>

      <section className="announcements-list">
        <div className="container">
          {announcements.length === 0 ? (
            <div className="empty-state">
              <h2>No announcements</h2>
              <p>Check back later for updates.</p>
            </div>
          ) : (
            <>
              <div className="announcements-grid">
                {announcements
                  .filter((a: Announcement) => a.is_published)
                  .map((announcement: Announcement) => (
                    <article key={announcement.id} className="announcement-card">
                      <div className="announcement-card-header">
                        <h2 className="announcement-title">{announcement.title}</h2>
                        <time className="announcement-date" dateTime={announcement.published_at || announcement.created_at}>
                          {new Date(announcement.published_at || announcement.created_at).toLocaleDateString("en-US", {
                            year: "numeric",
                            month: "long",
                            day: "numeric",
                          })}
                        </time>
                      </div>
                      <div className="announcement-content" dangerouslySetInnerHTML={{ __html: announcement.content }} />
                      {announcement.course_id && (
                        <Link href={`/courses/${announcement.course_id}`} className="announcement-course-link">
                          Related Course
                        </Link>
                      )}
                    </article>
                  ))}
              </div>

              {total_pages > 1 && (
                <nav className="pagination" aria-label="Announcements pagination">
                  <ul className="pagination-list">
                    {page > 1 && (
                      <li>
                        <Link href={`/announcements?page=${page - 1}`} className="pagination-link">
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
                            href={`/announcements?page=${pageNum}`}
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
                        <Link href={`/announcements?page=${page + 1}`} className="pagination-link">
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