/**
 * LMS Integration Layer
 * Connects MCP Server with LMS Assignment/Class Creation Flows
 */

import { MCPServer } from '../server';
import { AIRequest, AIResponse, CourseContext, AITaskType, AIProvider } from '../types';

export class LMSIntegration {
  private mcpServer: any;

  constructor(mcpServer: any) {
    this.mcpServer = mcpServer;
  }

  /**
   * Generate Assignment with AI (Claude)
   * Used in Instructor Assignment Creation Page
   */
  async generateAssignment(params: {
    courseId: string;
    title: string;
    description: string;
    type: 'essay' | 'quiz' | 'exam' | 'project' | 'homework';
    maxScore: number;
    weight: number;
    dueDate: string;
    instructions?: string;
    questions?: any[];
    autoOpenDate?: string;
    autoCloseDate?: string;
    allowedFileTypes?: string[];
    maxFileSizeMb?: number;
    maxSubmissionAttempts?: number;
    allowResubmission?: boolean;
    plagiarismCheck?: boolean;
  }): Promise<any> {
    const response = await this.executeTask({
      taskType: 'generate_assignment',
      provider: 'claude',
      courseId: params.courseId,
      parameters: {
        ...params,
        questions: params.questions || [],
      },
    });

    return response;
  }

  /**
   * Generate Class/Lesson with AI (Claude)
   * Used in Instructor Course/Class Creation
   */
  async generateClass(params: {
    courseId: string;
    weekNumber: number;
    title: string;
    description: string;
    learningObjectives: string[];
    duration: number; // minutes
    materials?: string[];
    activities?: string[];
  }): Promise<any> {
    return this.executeTask({
      taskType: 'generate_class',
      provider: 'claude',
      courseId: params.courseId,
      parameters: params,
    });
  }

  /**
   * Generate Full Course with Weekly Structure (Claude)
   */
  async generateCourse(params: {
    title: string;
    code: string;
    description: string;
    credits: number;
    weeks: number;
    learningObjectives: string[];
    prerequisites?: string[];
    departmentId?: string;
  }): Promise<any> {
    return this.executeTask({
      taskType: 'generate_course',
      provider: 'claude',
      courseId: '', // New course
      parameters: params,
    });
  }

  /**
   * Generate Questions (Gemini ONLY)
   * Used in Question Bank / Assignment Creation
   */
  async generateQuestions(params: {
    courseId: string;
    topic: string;
    count: number;
    types: ('multiple_choice' | 'essay' | 'short_answer' | 'true_false' | 'fill_in_blank')[];
    difficulty: 'easy' | 'medium' | 'hard';
    bloomLevel?: 'remember' | 'understand' | 'apply' | 'analyze' | 'evaluate' | 'create';
    assignmentId?: string;
  }): Promise<any> {
    // Force Gemini for questions
    return this.executeTask({
      taskType: 'generate_questions',
      provider: 'gemini',
      courseId: params.courseId,
      parameters: params,
    });
  }

  /**
   * Generate Practice Exercises (Gemini preferred)
   */
  async generatePractice(params: {
    courseId: string;
    topic: string;
    count: number;
    difficulty: 'easy' | 'medium' | 'hard';
    includeSolutions?: boolean;
  }): Promise<any> {
    return this.executeTask({
      taskType: 'generate_practice',
      provider: 'gemini',
      courseId: params.courseId,
      parameters: params,
    });
  }

  /**
   * Bulk Mark Submissions (Claude ONLY)
   */
  async bulkMarkSubmissions(params: {
    assignmentId: string;
    submissions: Array<{
      submissionId: string;
      studentId: string;
      content: string;
      files?: string[];
    }>;
    rubric: {
      criteria: Array<{
        name: string;
        weight: number;
        description: string;
        maxPoints: number;
      }>;
      maxScore: number;
    };
    provideFeedback: boolean;
  }): Promise<any> {
    return this.executeTask({
      taskType: 'bulk_mark',
      provider: 'claude',
      courseId: '',
      parameters: params,
    });
  }

  /**
   * Summarize Course Materials (Claude)
   */
  async summarizeMaterials(params: {
    courseId: string;
    materialIds: string[];
    focus?: string;
    format: 'summary' | 'study_guide' | 'key_points' | 'flashcards';
  }): Promise<any> {
    return this.executeTask({
      taskType: 'summarize_material',
      provider: 'claude',
      courseId: params.courseId,
      parameters: params,
    });
  }

  /**
   * Create Lesson Plan (Claude)
   */
  async createLessonPlan(params: {
    courseId: string;
    weekNumber: number;
    title: string;
    duration: number;
    learningObjectives: string[];
    materials?: string[];
    activities?: string[];
    assessments?: string[];
  }): Promise<any> {
    return this.executeTask({
      taskType: 'create_lesson_plan',
      provider: 'claude',
      courseId: params.courseId,
      parameters: params,
    });
  }

  /**
   * Execute AI Task via MCP Server
   */
  private async executeTask(request: {
    taskType: string;
    provider?: 'claude' | 'gemini';
    courseId: string;
    parameters: any;
  }): Promise<any> {
    // Determine provider based on task type
    const provider = this.determineProvider(params.taskType, params.provider);

    const response = await fetch('http://localhost:3001/api/ai/execute', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        taskType: params.taskType,
        provider: params.provider || this.determineProvider(params.taskType),
        courseId: params.courseId,
        parameters: params.parameters || params,
        userId: 'instructor-current', // Would come from auth
        courseId: params.courseId,
      }),
    });

    const response = await fetch('http://localhost:3001/api/ai/execute', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        taskType: params.taskType,
        provider: params.provider || this.determineProvider(params.taskType),
        courseId: params.courseId,
        parameters: params.parameters || params,
        userId: 'instructor-current',
        courseId: params.courseId,
      }),
    });

    return response.json();
  }

  private determineProvider(taskType: string, preferredProvider?: string): 'claude' | 'gemini' {
    // Explicit provider request
    if (preferredProvider) return preferredProvider as 'claude' | 'gemini';

    // Task-based routing
    const claudeTasks = [
      'generate_assignment',
      'generate_class',
      'generate_course',
      'generate_practice',
      'bulk_mark',
      'summarize_material',
      'create_lesson_plan',
    ];

    const geminiTasks = [
      'generate_questions',
      'generate_practice',
    ];

    if (claudeTasks.includes(taskType)) return 'claude';
    if (geminiTasks.includes(taskType)) return 'gemini';

    return 'claude'; // Default
  }
}

// Singleton instance
let integrationInstance: LMSIntegration | null = null;

export function getLMSIntegration(mcpServer?: any): LMSIntegration {
  if (!integrationInstance && mcpServer) {
    integrationInstance = new LMSIntegration(mcpServer);
  }
  return integrationInstance!;
}

export { LMSIntegration };