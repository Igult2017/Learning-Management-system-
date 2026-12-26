// Group and Discussion API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface Group {
  id: string;
  course_id: string;
  lesson_id?: string;
  name: string;
  description?: string;
  max_members: number;
  is_auto_enroll: boolean;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export interface GroupMember {
  id: string;
  group_id: string;
  student_id: string;
  student_name?: string;
  student_email?: string;
  role: "member" | "leader" | "moderator";
  joined_at: string;
  created_at: string;
  updated_at: string;
}

export interface GroupDiscussion {
  id: string;
  group_id: string;
  lesson_id?: string;
  title: string;
  description?: string;
  is_enabled: boolean;
  max_replies_per_student?: number;
  allow_edit_before_deadline: boolean;
  lock_after_deadline: boolean;
  deadline?: string;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export interface GroupDiscussionPost {
  id: string;
  discussion_id: string;
  author_id: string;
  author_name?: string;
  parent_id?: string;
  content: string;
  is_edited: boolean;
  edited_at?: string;
  created_at: string;
  updated_at: string;
}

export interface LatePenalty {
  id: string;
  course_id: string;
  assignment_id?: string;
  penalty_type: "points_per_day" | "percentage_per_day" | "flat_amount";
  penalty_value: number;
  max_penalty_percent?: number;
  grace_period_hours?: number;
  is_enabled: boolean;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export interface DiscussionSettings {
  id: string;
  course_id: string;
  lesson_id?: string;
  allow_student_edit: boolean;
  edit_deadline_hours?: number;
  max_replies_per_student?: number;
  auto_lock_after_deadline: boolean;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export interface GroupCreateData {
  course_id: string;
  lesson_id?: string;
  name: string;
  description?: string;
  max_members: number;
  is_auto_enroll: boolean;
}

export interface GroupMemberCreateData {
  student_id: string;
  role?: "member" | "leader" | "moderator";
}

export interface GroupDiscussionCreateData {
  group_id: string;
  lesson_id?: string;
  title: string;
  description?: string;
  is_enabled: boolean;
  max_replies_per_student?: number;
  allow_edit_before_deadline: boolean;
  lock_after_deadline: boolean;
  deadline?: string;
}

export interface GroupDiscussionPostCreateData {
  author_id: string;
  parent_id?: string;
  content: string;
}

export interface DiscussionSettingsCreateData {
  course_id: string;
  lesson_id?: string;
  allow_student_edit: boolean;
  edit_deadline_hours?: number;
  max_replies_per_student?: number;
  auto_lock_after_deadline: boolean;
}

export interface LatePenaltyCreateData {
  course_id: string;
  assignment_id?: string;
  penalty_type: "points_per_day" | "percentage_per_day" | "flat_amount";
  penalty_value: number;
  max_penalty_percent?: number;
  grace_period_hours?: number;
  is_enabled: boolean;
}

/*----------------------------------------------------------------------
 * Group API Functions
 *---------------------------------------------------------------------*/

export async function listGroups(
  courseId?: string,
  page = 1,
  perPage = 20,
): Promise<{ data: Group[]; total: number }> {
  const queryParams = new URLSearchParams({
    page: String(page),
    per_page: String(perPage),
    ...(courseId ? { course_id: courseId } : {}),
  });
  return apiFetch(`/group-management/groups?${queryParams}`);
}

export async function createGroup(data: GroupCreateData): Promise<{ data: Group }> {
  return apiFetch("/group-management/groups", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getGroup(id: string): Promise<{ data: Group }> {
  return apiFetch(`/group-management/groups/${id}`);
}

export async function updateGroup(
  id: string,
  data: Partial<GroupCreateData>,
): Promise<{ data: Group }> {
  return apiFetch(`/group-management/groups/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

export async function deleteGroup(id: string): Promise<void> {
  return apiFetch(`/group-management/groups/${id}`, {
    method: "DELETE",
  });
}

export async function listGroupMembers(
  groupId: string,
): Promise<{ data: GroupMember[] }> {
  return apiFetch(`/group-management/groups/${groupId}/members`);
}

export async function addGroupMember(
  groupId: string,
  data: GroupMemberCreateData,
): Promise<{ data: GroupMember }> {
  return apiFetch(`/group-management/groups/${groupId}/members`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function removeGroupMember(
  groupId: string,
  studentId: string,
): Promise<void> {
  return apiFetch(`/group-management/groups/${groupId}/members/${studentId}`, {
    method: "DELETE",
  });
}

/*----------------------------------------------------------------------
 * Group Discussion API Functions
 *---------------------------------------------------------------------*/

export async function listGroupDiscussions(
  groupId: string,
  page = 1,
  perPage = 20,
): Promise<{ data: GroupDiscussion[]; total: number }> {
  const queryParams = new URLSearchParams({
    page: String(page),
    per_page: String(perPage),
    group_id: groupId,
  });
  return apiFetch(`/group-management/groups/${groupId}/discussions?${queryParams}`);
}

export async function createGroupDiscussion(
  data: GroupDiscussionCreateData,
): Promise<{ data: GroupDiscussion }> {
  return apiFetch("/group-management/groups/:group_id/discussions", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getGroupDiscussion(id: string): Promise<{ data: GroupDiscussion }> {
  return apiFetch(`/group-management/groups/:group_id/discussions/${id}`);
}

export async function updateGroupDiscussion(
  id: string,
  data: Partial<GroupDiscussionCreateData>,
): Promise<{ data: GroupDiscussion }> {
  return apiFetch(`/group-management/groups/:group_id/discussions/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

export async function deleteGroupDiscussion(id: string): Promise<void> {
  return apiFetch(`/group-management/groups/:group_id/discussions/${id}`, {
    method: "DELETE",
  });
}

export async function listDiscussionPosts(
  discussionId: string,
): Promise<{ data: GroupDiscussionPost[] }> {
  return apiFetch(`/group-management/discussions/${discussionId}/posts`);
}

export async function createDiscussionPost(
  discussionId: string,
  data: GroupDiscussionPostCreateData,
): Promise<{ data: GroupDiscussionPost }> {
  return apiFetch(
    `/group-management/discussions/${discussionId}/posts`,
    {
      method: "POST",
      body: JSON.stringify(data),
    },
  );
}

export async function updateDiscussionPost(
  discussionId: string,
  postId: string,
  data: Partial<GroupDiscussionPostCreateData>,
): Promise<{ data: GroupDiscussionPost }> {
  return apiFetch(
    `/group-management/discussions/${discussionId}/posts/${postId}`,
    {
      method: "PUT",
      body: JSON.stringify(data),
    },
  );
}

export async function deleteDiscussionPost(
  discussionId: string,
  postId: string,
): Promise<void> {
  return apiFetch(
    `/group-management/discussions/${discussionId}/posts/${postId}`,
    {
      method: "DELETE",
    },
  );
}

/*----------------------------------------------------------------------
 * Late Penalty API Functions
 *---------------------------------------------------------------------*/

export async function listLatePenalties(
  courseId: string,
): Promise<{ data: LatePenalty[] }> {
  return apiFetch(`/group-management/courses/${courseId}/late-penalties`);
}

export async function createLatePenalty(
  data: LatePenaltyCreateData,
): Promise<{ data: LatePenalty }> {
  return apiFetch(`/group-management/courses/${data.course_id}/late-penalties`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getLatePenalty(id: string): Promise<{ data: LatePenalty }> {
  return apiFetch(`/group-management/courses/:course_id/late-penalties/${id}`);
}

/*----------------------------------------------------------------------
 * Discussion Settings API Functions
 *---------------------------------------------------------------------*/

export async function listDiscussionSettings(
  courseId: string,
): Promise<{ data: DiscussionSettings[] }> {
  return apiFetch(`/group-management/courses/${courseId}/discussion-settings`);
}

export async function createDiscussionSettings(
  data: DiscussionSettingsCreateData,
): Promise<{ data: DiscussionSettings }> {
  return apiFetch(
    `/group-management/courses/${data.course_id}/discussion-settings`,
    {
      method: "POST",
      body: JSON.stringify(data),
    },
  );
}

export async function updateDiscussionSettings(
  id: string,
  data: Partial<DiscussionSettingsCreateData>,
): Promise<{ data: DiscussionSettings }> {
  return apiFetch(
    `/group-management/courses/:course_id/discussion-settings/${id}`,
    {
      method: "PUT",
      body: JSON.stringify(data),
    },
  );
}
