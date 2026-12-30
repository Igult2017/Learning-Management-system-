import { Metadata } from "next";
import Link from "next/link";
import { listPublishedBlogPosts, BlogPost } from "@/lib/api";

export const metadata: Metadata = {
  title: "Blog | College LMS",
  description: "Latest news, updates, and articles from our college community.",
};

interface BlogListPageProps {
  searchParams: Promise<{ page?: string; search?: string }>;
}

async function getPosts(page: number, search: string) {
  const res = await listPublishedBlogPosts({ page, per_page: 9, search: search || undefined });
  return res;
}

export default async function BlogListPage({ searchParams }: BlogListPageProps) {
  const params = await searchParams;
  const page = parseInt(params.page || "1", 10);
  const search = params.search || "";
  const { data: posts, total, total_pages } = await getPosts(page, search);

  return (
    <div className="blog-list-page">
      <section className="page-hero">
        <div className="container">
          <h1>Blog</h1>
          <p>Latest news, insights, and stories from our college community</p>
        </div>
      </section>

      <section className="blog-search">
        <div className="container">
          <form method="GET" action="/blog">
            <div className="search-form">
              <input
                type="search"
                name="search"
                placeholder="Search articles..."
                value={search}
                className="search-input"
              />
              <button type="submit" className="btn btn-primary">Search</button>
              {search && (
                <Link href="/blog" className="btn btn-secondary">Clear</Link>
              )}
            </div>
          </form>
        </div>
      </section>

      <section className="blog-grid-section">
        <div className="container">
          {posts.length === 0 ? (
            <div className="empty-state">
              <h2>No articles found</h2>
              <p>{search ? "Try a different search term." : "Check back soon for new content."}</p>
            </div>
          ) : (
            <>
              <div className="blog-grid">
                {posts.map((post: BlogPost) => (
                  <article key={post.id} className="blog-card">
                    {post.featured_image && (
                      <div className="blog-card-image">
                        <Link href={`/blog/${post.slug}`}>
                          <img src={post.featured_image} alt={post.title} loading="lazy" />
                        </Link>
                      </div>
                    )}
                    <div className="blog-card-content">
                      <div className="blog-card-meta">
                        <time dateTime={post.published_at || post.created_at}>
                          {new Date(post.published_at || post.created_at).toLocaleDateString("en-US", {
                            year: "numeric",
                            month: "long",
                            day: "numeric",
                          })}
                        </time>
                        {post.author_name && (
                          <span className="author">By {post.author_name}</span>
                        )}
                      </div>
                      <h2 className="blog-card-title">
                        <Link href={`/blog/${post.slug}`}>{post.title}</Link>
                      </h2>
                      {post.excerpt && (
                        <p className="blog-card-excerpt">{post.excerpt}</p>
                      )}
                      <Link href={`/blog/${post.slug}`} className="read-more">
                        Read more →
                      </Link>
                    </div>
                  </article>
                ))}
              </div>

              {total_pages > 1 && (
                <nav className="pagination" aria-label="Blog posts pagination">
                  <ul className="pagination-list">
                    {page > 1 && (
                      <li>
                        <Link href={`/blog?page=${page - 1}${search ? `&search=${encodeURIComponent(search)}` : ""}`} className="pagination-link">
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
                            href={`/blog?page=${pageNum}${search ? `&search=${encodeURIComponent(search)}` : ""}`}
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
                        <Link href={`/blog?page=${page + 1}${search ? `&search=${encodeURIComponent(search)}` : ""}`} className="pagination-link">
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