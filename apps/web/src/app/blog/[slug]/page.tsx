import { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { getBlogPostBySlug, BlogPost } from "@/lib/api";

interface BlogPostPageProps {
  params: Promise<{ slug: string }>;
}

export async function generateMetadata({ params }: BlogPostPageProps): Promise<Metadata> {
  const { slug } = await params;
  try {
    const { data: post } = await getBlogPostBySlug(slug);
    return {
      title: `${post.title} | College LMS Blog`,
      description: post.excerpt || post.content.substring(0, 160),
      openGraph: {
        title: post.title,
        description: post.excerpt || post.content.substring(0, 160),
        type: "article",
        publishedTime: post.published_at || post.created_at,
        authors: post.author_name ? [post.author_name] : undefined,
        images: post.featured_image ? [{ url: post.featured_image }] : [],
      },
    };
  } catch {
    return { title: "Article Not Found | College LMS Blog" };
  }
}

export default async function BlogPostPage({ params }: BlogPostPageProps) {
  const { slug } = await params;

  let post: BlogPost;
  try {
    const res = await getBlogPostBySlug(slug);
    post = res.data;
  } catch {
    notFound();
  }

  if (post.status !== "Published") {
    notFound();
  }

  return (
    <article className="blog-post-page">
      <header className="blog-post-header">
        <div className="container">
          <nav className="breadcrumb" aria-label="Breadcrumb">
            <ol>
              <li><Link href="/">Home</Link></li>
              <li><Link href="/blog">Blog</Link></li>
              <li aria-current="page">{post.title}</li>
            </ol>
          </nav>
          <h1>{post.title}</h1>
          <div className="blog-post-meta">
            <time dateTime={post.published_at || post.created_at}>
              {new Date(post.published_at || post.created_at).toLocaleDateString("en-US", {
                year: "numeric",
                month: "long",
                day: "numeric",
              })}
            </time>
            {post.author_name && (
              <>
                <span className="separator">·</span>
                <span className="author">By {post.author_name}</span>
              </>
            )}
            {post.author_role && (
              <>
                <span className="separator">·</span>
                <span className="role">{post.author_role}</span>
              </>
            )}
          </div>
        </div>
      </header>

      {post.featured_image && (
        <div className="blog-post-featured-image">
          <img src={post.featured_image} alt={post.title} />
        </div>
      )}

      <div className="blog-post-content container">
        <div className="blog-post-body" dangerouslySetInnerHTML={{ __html: post.content }} />
      </div>

      <footer className="blog-post-footer">
        <div className="container">
          <nav className="blog-post-navigation">
            <Link href="/blog" className="btn btn-secondary">
              ← Back to Blog
            </Link>
          </nav>
        </div>
      </footer>
    </article>
  );
}