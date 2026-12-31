// AI API Client for LMS MCP Server Integration

const MCP_BASE_URL = process.env.NEXT_PUBLIC_MCP_URL || 'http://localhost:3001';

export interface AIGenerateAssignmentRequest {
  course_id: string;
  title: string;
  description: string;
  instructions?: string;
  max_score: number;
  weight: number;
  release_date: string;
  due_date: string;
  late_deadline?: string;
  grace_period_minutes?: number;
  late_penalty_per_day?: number;
  allowed_file_types?: string[];
  max_file_size_mb?: number;
  max_submission_attempts?: number;
  allow_resubmission?: boolean;
  resubmission_deadline?: string;
  plagiarism_check?: boolean;
  grade_publish_date?: string;
  is_group_assignment?: boolean;
  max_group_size?: number;
  auto_open_date?: string;
  auto_close_date?: string;
  is_scheduled?: boolean;
  questions?: Array<{
    question_text: string;
    question_type: string;
    options?: string[];
    correct_answer?: string;
    points: number;
    order_index: number;
  }>;
}

export interface AIGenerateAssignmentResponse {
  data?: {
    title: string;
    description: string;
    instructions?: string;
    questions?: Array<{
      question_text: string;
      question_type: string;
      options?: string[];
      correct_answer?: string;
      points: number;
      order_index: number;
    }>;
  };
  error?: string;
}

export interface AIGenerateQuestionsRequest {
  course_id: string;
  topic: string;
  count: number;
  types: ('multiple_choice' | 'essay' | 'short_answer' | 'true_false' | 'fill_in_blank')[];
  difficulty?: 'easy' | 'medium' | 'hard';
  bloom_level?: 'remember' | 'understand' | 'apply' | 'analyze' | 'evaluate' | 'create';
  assignment_id?: string;
}

export interface AIGenerateQuestionsResponse {
  data?: Array<{
    question_text: string;
    question_type: string;
    options?: string[];
    correct_answer?: string;
    points: number;
    order_index: number;
  }>;
  error?: string;
}

export interface AIGenerateClassRequest {
  course_id: string;
  week_number: number;
  title: string;
  description: string;
  learning_objectives: string[];
  duration: number;
  materials?: string[];
  activities?: string[];
}

export interface AIBulkMarkRequest {
  assignment_id: string;
  submissions: Array<{
    submission_id: string;
    student_id: string;
    content: string;
    files?: string[];
  }>;
  rubric: {
    criteria: Array<{
      name: string;
      weight: number;
      description: string;
      max_points: number;
    }>;
    max_score: number;
  };
  provide_feedback: boolean;
}

/**
 * Generate Assignment with AI (Claude)
 */
export async function generateAssignmentWithAI(
  data: AIGenerateAssignmentRequest
): Promise<AIGenerateAssignmentResponse> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'generate_assignment',
      provider: 'claude',
      courseId: data.course_id,
      parameters: data,
      userId: 'instructor-current',
      courseId: data.course_id,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to generate assignment');
  }

  return response.json();
}

/**
 * Generate Questions with AI (Gemini ONLY)
 */
export async function generateQuestionsWithAI(
  data: AIGenerateQuestionsRequest
): Promise<AIGenerateQuestionsResponse> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'generate_questions',
      provider: 'gemini',
      courseId: data.course_id,
      parameters: data,
      userId: 'instructor-current',
      courseId: data.course_id,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to generate questions');
  }

  return response.json();
}

/**
 * Generate Class/Lesson with AI (Claude)
 */
export async function generateClassWithAI(
  data: AIGenerateClassRequest
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'generate_class',
      provider: 'claude',
      courseId: data.course_id,
      parameters: data,
      userId: 'instructor-current',
      courseId: data.course_id,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to generate class');
  }

  return response.json();
}

export interface AIGenerateClassRequest {
  course_id: string;
  week_number: number;
  title: string;
  description: string;
  learning_objectives: string[];
  duration: number;
  materials?: string[];
  activities?: string[];
}

/**
 * Generate Practice Exercises (Gemini preferred)
 */
export async function generatePracticeWithAI(
  courseId: string,
  topic: string,
  count: number,
  difficulty: 'easy' | 'medium' | 'hard',
  includeSolutions?: boolean
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'generate_practice',
      provider: 'gemini',
      courseId,
      parameters: {
        topic,
        count,
        difficulty,
        includeSolutions: includeSolutions ?? true,
      },
      userId: 'instructor-current',
      courseId,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to generate practice');
  }

  return response.json();
}

/**
 * Bulk Mark Submissions (Claude ONLY)
 */
export async function bulkMarkWithAI(
  assignmentId: string,
  submissions: Array<{
    submissionId: string;
    studentId: string;
    content: string;
    files?: string[];
  }>,
  rubric: {
    criteria: Array<{
      name: string;
      weight: number;
      description: string;
      maxPoints: number;
    }>;
    maxScore: number;
  },
  provideFeedback: boolean
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'bulk_mark',
      provider: 'claude',
      courseId: '',
      parameters: {
        assignmentId,
        submissions,
        rubric,
        provideFeedback: true,
      },
      userId: 'instructor-current',
      courseId: '',
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to bulk mark');
  }

  return response.json();
}

/**
 * Summarize Course Materials (Claude)
 */
export async function summarizeMaterialsWithAI(
  courseId: string,
  materialIds: string[],
  focus?: string,
  format: 'summary' | 'study_guide' | 'key_points' | 'flashcards' = 'summary'
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'summarize_material',
      provider: 'claude',
      courseId,
      parameters: {
        materialIds,
        focus,
        format,
      },
      userId: 'instructor-current',
      courseId,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to summarize materials');
  }

  return response.json();
}

/**
 * Create Lesson Plan (Claude)
 */
export async function createLessonPlanWithAI(
  courseId: string,
  weekNumber: number,
  title: string,
  duration: number,
  learningObjectives: string[],
  materials?: string[],
  activities?: string[],
  assessments?: string[]
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'create_lesson_plan',
      provider: 'claude',
      courseId,
      parameters: {
        weekNumber,
        title,
        duration,
        learningObjectives,
        materials,
        activities,
        assessments,
      },
      userId: 'instructor-current',
      courseId,
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to create lesson plan');
  }

  return response.json();
}

/**
 * Generate Full Course (Claude)
 */
export async function generateCourseWithAI(
  title: string,
  code: string,
  description: string,
  credits: number,
  weeks: number,
  learningObjectives: string[],
  prerequisites?: string[],
  departmentId?: string
): Promise<any> {
  const response = await fetch(`${MCP_BASE_URL}/api/ai/execute`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      taskType: 'generate_course',
      provider: 'claude',
      courseId: '',
      parameters: {
        title,
        code,
        description,
        credits,
        weeks,
        learningObjectives,
        prerequisites,
        departmentId,
      },
      userId: 'instructor-current',
      courseId: '',
    }),
  });

  if (!response.ok) {
    const error = await response.json();
    throw new Error(error.error || 'Failed to generate course');
  }

  return response.json();
}