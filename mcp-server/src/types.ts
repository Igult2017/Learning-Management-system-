/**
 * MCP Server Types - LMS AI Integration
 * Routes: Claude for assignments/classes, Gemini for questions only
 */

export type AIProvider = 'claude' | 'gemini' | 'openai';

export type AITaskType = 
  | 'generate_assignment'
  | 'generate_class'
  | 'generate_course'
  | 'generate_questions'
  | 'generate_practice'
  | 'bulk_mark'
  | 'summarize_material'
  | 'create_lesson_plan';

export interface CourseMaterial {
  id: string;
  courseId: string;
  title: string;
  type: 'document' | 'video' | 'audio' | 'pdf' | 'text' | 'link';
  content?: string;
  url?: string;
  metadata?: Record<string, any>;
  uploadedAt: Date;
}

export interface CourseContext {
  courseId: string;
  courseName: string;
  courseCode: string;
  description?: string;
  syllabus?: string;
  learningObjectives?: string[];
  materials: CourseMaterial[];
  weeks?: CourseWeek[];
  assignments?: AssignmentSummary[];
}

export interface CourseWeek {
  weekNumber: number;
  title: string;
  description?: string;
  learningObjectives?: string[];
  autoOpenDate?: Date;
  autoCloseDate?: Date;
  assignments: AssignmentSummary[];
  discussions: DiscussionSummary[];
  materials: CourseMaterial[];
}

export interface AssignmentSummary {
  id: string;
  title: string;
  description?: string;
  type: 'essay' | 'quiz' | 'exam' | 'project' | 'homework';
  dueDate?: Date;
  maxScore: number;
  weight: number;
  status: 'draft' | 'published' | 'closed';
  questions?: QuestionSummary[];
}

export interface QuestionSummary {
  id: string;
  text: string;
  type: 'multiple_choice' | 'essay' | 'short_answer' | 'true_false' | 'file_upload' | 'fill_in_blank';
  points: number;
  options?: string[];
  correctAnswer?: string;
}

export interface DiscussionSummary {
  id: string;
  title: string;
  content?: string;
  isRequired: boolean;
}

export interface AIRequest {
  taskType: AITaskType;
  provider?: AIProvider;
  context: CourseContext;
  parameters: Record<string, any>;
  userId: string;
  courseId: string;
}

export interface AIResponse {
  success: boolean;
  provider: AIProvider;
  data: any;
  tokensUsed?: number;
  cost?: number;
  error?: string;
}

export interface ProviderConfig {
  name: AIProvider;
  apiKey: string;
  model: string;
  maxTokens: number;
  temperature: number;
  supportsStreaming: boolean;
  maxContextLength: number;
  capabilities: AITaskType[];
}

export interface MCPTool {
  name: string;
  description: string;
  inputSchema: any;
  handler: (args: any, context: CourseContext) => Promise<any>;
}

export interface MCPResource {
  uri: string;
  name: string;
  description: string;
  mimeType: string;
  content?: string;
}

export interface MCPPrompt {
  name: string;
  description: string;
  arguments: any[];
}