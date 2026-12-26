// AI Integration API types and functions for the college LMS API.
// Supports Gemini, DeepSeek, ChatGPT, and Claude via API integration.

export interface AIProvider {
  id: string;
  name: string;
  provider_type: 'gemini' | 'deepseek' | 'chatgpt' | 'claude';
  api_endpoint: string;
  api_key_configured: boolean;
  is_active: boolean;
  models: string[];
  created_at: string;
  updated_at: string;
}

export interface AIProviderConfig {
  provider_type: 'gemini' | 'deepseek' | 'chatgpt' | 'claude';
  api_key: string;
  api_endpoint?: string;
  models?: string[];
  is_active: boolean;
}

export interface AIQuestionGenerationRequest {
  course_id?: string;
  material_ids?: string[];
  topic?: string;
  question_type: 'multiple_choice' | 'true_false' | 'short_answer' | 'essay';
  difficulty: 'easy' | 'medium' | 'hard';
  num_questions: number;
  provider_type?: 'gemini' | 'deepseek' | 'chatgpt' | 'claude';
}

export interface AIQuestionGenerationResponse {
  questions: Array<{
    title: string;
    question_text: string;
    question_type: string;
    difficulty: string;
    options?: any;
    correct_answer?: string;
    explanation?: string;
    points: number;
  }>;
  provider_used: string;
  model_used: string;
  tokens_used: number;
}

export interface AIBulkMarkingRequest {
  assignment_id: string;
  submission_ids: string[];
  provider_type?: 'gemini' | 'deepseek' | 'chatgpt' | 'claude';
  grading_criteria?: string;
}

export interface AIBulkMarkingResponse {
  results: Array<{
    submission_id: string;
    student_id: string;
    student_name: string;
    score: number;
    max_score: number;
    feedback: string;
    ai_confidence: number;
  }>;
  provider_used: string;
  tokens_used: number;
}

export interface AIPracticeExerciseRequest {
  course_id: string;
  topic?: string;
  question_type: 'multiple_choice' | 'true_false' | 'short_answer' | 'essay';
  difficulty: 'easy' | 'medium' | 'hard';
  num_questions: number;
  provider_type?: 'gemini' | 'deepseek' | 'chatgpt' | 'claude';
}

export interface AIPracticeExerciseResponse {
  exercise_id: string;
  title: string;
  questions: Array<{
    title: string;
    question_text: string;
    question_type: string;
    difficulty: string;
    options?: any;
    correct_answer?: string;
    explanation?: string;
    points: number;
  }>;
  provider_used: string;
  tokens_used: number;
}

export interface AIUsageLog {
  id: string;
  instructor_id: string;
  provider_type: string;
  operation_type: 'question_generation' | 'bulk_marking' | 'practice_exercise';
  tokens_used: number;
  cost_estimate: number;
  created_at: string;
}

// AI Provider API functions
export async function listAIProviders(): Promise<{ data: AIProvider[] }> {
  return apiFetch('/ai/providers');
}

export async function configureAIProvider(
  data: AIProviderConfig,
): Promise<{ data: AIProvider }> {
  return apiFetch('/ai/providers', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function updateAIProvider(
  id: string,
  data: Partial<AIProviderConfig>,
): Promise<{ data: AIProvider }> {
  return apiFetch(`/ai/providers/${id}`, {
    method: 'PUT',
    body: JSON.stringify(data),
  });
}

export async function deleteAIProvider(id: string): Promise<void> {
  return apiFetch(`/ai/providers/${id}`, {
    method: 'DELETE',
  });
}

export async function testAIProvider(
  id: string,
): Promise<{ success: boolean; message: string }> {
  return apiFetch(`/ai/providers/${id}/test`, {
    method: 'POST',
  });
}

// AI Question Generation
export async function generateQuestions(
  data: AIQuestionGenerationRequest,
): Promise<AIQuestionGenerationResponse> {
  return apiFetch('/ai/generate-questions', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

// AI Bulk Marking
export async function bulkMarkSubmissions(
  data: AIBulkMarkingRequest,
): Promise<AIBulkMarkingResponse> {
  return apiFetch('/ai/bulk-mark', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

// AI Practice Exercise Generation
export async function generatePracticeExercise(
  data: AIPracticeExerciseRequest,
): Promise<AIPracticeExerciseResponse> {
  return apiFetch('/ai/generate-practice', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

// AI Usage Logs
export async function listAIUsageLogs(
  page = 1,
  perPage = 20,
): Promise<{ data: AIUsageLog[]; total: number }> {
  return apiFetch(`/ai/usage?page=${page}&per_page=${perPage}`);
}
