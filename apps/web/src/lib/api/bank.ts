// Question Bank API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface Question {
  id: string;
  instructor_id: string;
  course_id?: string;
  title: string;
  question_text: string;
  question_type: "multiple_choice" | "true_false" | "short_answer" | "essay";
  difficulty: "easy" | "medium" | "hard";
  options?: any;
  correct_answer?: string;
  explanation?: string;
  points: number;
  tags?: string[];
  is_active: boolean;
  is_public: boolean;
  usage_count: number;
  created_at: string;
  updated_at: string;
}

export interface QuestionBank {
  id: string;
  instructor_id: string;
  course_id?: string;
  name: string;
  description?: string;
  is_public: boolean;
  question_count: number;
  created_at: string;
  updated_at: string;
}

export interface QuestionBankQuestion {
  id: string;
  question_bank_id: string;
  question_id: string;
  order_index: number;
  created_at: string;
  updated_at: string;
}

export interface QuestionCreateData {
  instructor_id: string;
  course_id?: string;
  title: string;
  question_text: string;
  question_type: "multiple_choice" | "true_false" | "short_answer" | "essay";
  difficulty: "easy" | "medium" | "hard";
  options?: any;
  correct_answer?: string;
  explanation?: string;
  points: number;
  tags?: string[];
  is_public: boolean;
}

export interface QuestionBankCreateData {
  instructor_id: string;
  course_id?: string;
  name: string;
  description?: string;
  is_public: boolean;
}

export interface AddQuestionToBankData {
  question_id: string;
  order_index: number;
}

// Question API functions
export async function listQuestions(
  page = 1,
  perPage = 20,
  params?: {
    search?: string;
    instructor_id?: string;
    course_id?: string;
    question_type?: string;
    difficulty?: string;
    is_public?: boolean;
  },
): Promise<{ data: Question[]; total: number }> {
  const queryParams = new URLSearchParams({
    page: String(page),
    per_page: String(perPage),
    ...(params?.search && { search: params.search }),
    ...(params?.instructor_id && { instructor_id: params.instructor_id }),
    ...(params?.course_id && { course_id: params.course_id }),
    ...(params?.question_type && { question_type: params.question_type }),
    ...(params?.difficulty && { difficulty: params.difficulty }),
    ...(params?.is_public !== undefined && { is_public: String(params.is_public) }),
  });
  return apiFetch(`/question-management/questions?${queryParams}`);
}

export async function createQuestion(
  data: QuestionCreateData,
): Promise<{ data: Question }> {
  return apiFetch("/question-management/questions", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getQuestion(id: string): Promise<{ data: Question }> {
  return apiFetch(`/question-management/questions/${id}`);
}

export async function updateQuestion(
  id: string,
  data: Partial<QuestionCreateData>,
): Promise<{ data: Question }> {
  return apiFetch(`/question-management/questions/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

export async function deleteQuestion(id: string): Promise<void> {
  return apiFetch(`/question-management/questions/${id}`, {
    method: "DELETE",
  });
}

// Question Bank API functions
export async function listQuestionBanks(
  page = 1,
  perPage = 20,
): Promise<{ data: QuestionBank[]; total: number }> {
  return apiFetch(
    `/question-management/question-banks?page=${page}&per_page=${perPage}`,
  );
}

export async function createQuestionBank(
  data: QuestionBankCreateData,
): Promise<{ data: QuestionBank }> {
  return apiFetch("/question-management/question-banks", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getQuestionBank(id: string): Promise<{ data: QuestionBank }> {
  return apiFetch(`/question-management/question-banks/${id}`);
}

export async function updateQuestionBank(
  id: string,
  data: Partial<QuestionBankCreateData>,
): Promise<{ data: QuestionBank }> {
  return apiFetch(`/question-management/question-banks/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

export async function deleteQuestionBank(id: string): Promise<void> {
  return apiFetch(`/question-management/question-banks/${id}`, {
    method: "DELETE",
  });
}

// Questions in Bank API functions
export async function listQuestionsInBank(
  bankId: string,
): Promise<{ data: Question[] }> {
  return apiFetch(
    `/question-management/question-banks/${bankId}/questions`,
  );
}

export async function addQuestionToBank(
  bankId: string,
  data: AddQuestionToBankData,
): Promise<{ data: QuestionBankQuestion }> {
  return apiFetch(
    `/question-management/question-banks/${bankId}/questions`,
    {
      method: "POST",
      body: JSON.stringify(data),
    },
  );
}

export async function removeQuestionFromBank(
  bankId: string,
  questionId: string,
): Promise<void> {
  return apiFetch(
    `/question-management/question-banks/${bankId}/questions/${questionId}`,
    {
      method: "DELETE",
    },
  );
}

// Add question to library
export async function addQuestionToLibrary(
  id: string,
): Promise<{ data: Question }> {
  return apiFetch(
    `/question-management/questions/${id}/add-to-library`,
    {
      method: "POST",
    },
  );
}
