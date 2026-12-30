// Blog API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface BlogPost {
  id: string;
  author_id: string;
  author_name?: string;
  author_role?: string;
  title: string;
  slug: string;
  content: string;
  excerpt?: string;
  featured_image?: string;
  status: "Draft" | "Published" | "Archived";
  published_at?: string;
  created_at: string;
  updated_at: string;
}

export interface BlogPostCreateData {
  author_id: string;
  title: string;
  slug: string;
  content: string;
  excerpt?: string;
  featured_image?: string;
  status?: "Draft" | "Published" | "Archived";
}

export interface BlogPostUpdateData {
  title?: string;
  slug?: string;
  content?: string;
  excerpt?: string;
  featured_image?: string;
  status?: "Draft" | "Published" | "Archived";
}

export interface BlogPostListParams {
  page?: number;
  per_page?: number;
  search?: string;
  status?: string;
  author_id?: string;
}

export interface PaginatedBlogPosts {
  data: BlogPost[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

/**
 * Get published blog posts (public)
 */
export async function listPublishedBlogPosts(
  params: BlogPostListParams = {}
): Promise<PaginatedBlogPosts> {
  const queryParams = new URLSearchParams();
  Object.entries(params).forEach(([key, value]) => {
    if (value !== undefined && value !== null) {
      queryParams.append(key, String(value));
    }
  });
  queryParams.append("status", "Published");
  return apiFetch(`/blogs?${queryParams}`);
}

/**
 * Get all blog posts (admin/instructor)
 */
export async function listBlogPosts(
  page = 1,
  perPage = 20,
  params: Partial<BlogPostListParams> = {}
): Promise<PaginatedBlogPosts> {
  const queryParams = new URLSearchParams({
    page: String(page),
    per_page: String(perPage),
    ...params,
  });
  return apiFetch(`/blogs?${queryParams}`);
}

/**
 * Get blog post by ID
 */
export async function getBlogPost(id: string): Promise<{ data: BlogPost }> {
  return apiFetch(`/blogs/${id}`);
}

/**
 * Get blog post by slug (public)
 */
export async function getBlogPostBySlug(slug: string): Promise<{ data: BlogPost }> {
  return apiFetch(`/blogs/slug/${slug}`);
}

/**
 * Create blog post
 */
export async function createBlogPost(
  data: BlogPostCreateData,
): Promise<{ data: BlogPost }> {
  return apiFetch("/blogs", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Update blog post
 */
export async function updateBlogPost(
  id: string,
  data: BlogPostUpdateData,
): Promise<{ data: BlogPost }> {
  return apiFetch(`/blogs/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

/**
 * Delete blog post
 */
export async function deleteBlogPost(id: string): Promise<void> {
  await apiFetch(`/blogs/${id}`, {
    method: "DELETE",
  });
}

/**
 * Publish blog post
 */
export async function publishBlogPost(id: string): Promise<{ data: BlogPost }> {
  return apiFetch(`/blogs/${id}/publish`, {
    method: "POST",
  });
}

/**
 * Archive blog post
 */
export async function archiveBlogPost(id: string): Promise<{ data: BlogPost }> {
  return apiFetch(`/blogs/${id}/archive`, {
    method: "POST",
  });
}

/**
 * Get instructor's blog posts
 */
export async function listInstructorBlogPosts(
  page = 1,
  perPage = 20,
): Promise<PaginatedBlogPosts> {
  return apiFetch(`/instructor/blogs?page=${page}&per_page=${perPage}`);
}

/**
 * Create instructor blog post
 */
export async function createInstructorBlogPost(
  data: BlogPostCreateData,
): Promise<{ data: BlogPost }> {
  return apiFetch("/instructor/blogs", {
    method: "POST",
    body: JSON.stringify(data),
  });
}