/**
 * MCP Server Configuration
 * Provider routing: Claude for assignments/classes, Gemini for questions
 */

import { ProviderConfig, AIProvider, AITaskType } from './types';

export const PROVIDER_CONFIGS: Record<AIProvider, ProviderConfig> = {
  claude: {
    name: 'claude',
    apiKey: process.env.CLAUDE_API_KEY || '',
    model: 'claude-3-5-sonnet-20241022',
    maxTokens: 8192,
    temperature: 0.3,
    supportsStreaming: true,
    maxContextLength: 200000,
    capabilities: [
      'generate_assignment',
      'generate_class',
      'generate_course',
      'generate_practice',
      'bulk_mark',
      'summarize_material',
      'create_lesson_plan',
      'grade_essay',
      'create_rubric',
      'generate_syllabus',
    ],
  },
  gemini: {
    name: 'gemini',
    apiKey: process.env.GEMINI_API_KEY || '',
    model: 'gemini-1.5-pro',
    maxTokens: 8192,
    temperature: 0.2,
    supportsStreaming: true,
    maxContextLength: 1000000,
    capabilities: [
      'generate_questions',
      'generate_practice',
      'summarize_material',
      'generate_flashcards',
      'generate_multiple_choice',
      'generate_true_false',
      'generate_short_answer',
      'generate_fill_in_blank',
    ],
  },
  openai: {
    name: 'openai',
    apiKey: process.env.OPENAI_API_KEY || '',
    model: 'gpt-4-turbo-preview',
    maxTokens: 4096,
    temperature: 0.3,
    supportsStreaming: true,
    maxContextLength: 128000,
    capabilities: [
      'generate_questions',
      'generate_practice',
      'summarize_material',
    ],
  },
};

/**
 * Task-to-Provider Routing Rules
 * - Claude: assignments, classes, courses, lesson plans, bulk marking, summaries
 * - Gemini: questions only (multiple choice, essay, short answer, etc.)
 * - OpenAI: fallback for questions, practice generation
 */
export const TASK_PROVIDER_MAP: Record<string, AIProvider[]> = {
  generate_assignment: ['claude'],
  generate_class: ['claude'],
  generate_course: ['claude'],
  generate_questions: ['gemini', 'openai'],
  generate_practice: ['gemini', 'openai', 'claude'],
  bulk_mark: ['claude'],
  summarize_material: ['gemini', 'claude', 'openai'],
  create_lesson_plan: ['claude'],
  generate_flashcards: ['gemini'],
  generate_multiple_choice: ['gemini'],
  generate_true_false: ['gemini'],
  generate_short_answer: ['gemini'],
  generate_fill_in_blank: ['gemini'],
};

export const DEFAULT_PROVIDER: AIProvider = 'claude';
export const QUESTIONS_ONLY_PROVIDER: AIProvider = 'gemini';

export function getProviderForTask(taskType: AITaskType, preferredProvider?: AIProvider): AIProvider {
  // If user explicitly requests a provider, honor it
  if (preferredProvider) {
    return preferredProvider;
  }

  const providers = TASK_PROVIDER_MAP[taskType];
  if (providers && providers.length > 0) {
    return providers[0];
  }

  return DEFAULT_PROVIDER;
}

export function isTaskSupportedByProvider(taskType: AITaskType, provider: AIProvider): boolean {
  const config = PROVIDER_CONFIGS[provider];
  return config.capabilities.includes(taskType);
}

export function getAvailableProvidersForTask(taskType: AITaskType): AIProvider[] {
  return TASK_PROVIDER_MAP[taskType] || [DEFAULT_PROVIDER];
}

export const MCP_SERVER_CONFIG = {
  name: 'lms-mcp-server',
  version: '1.0.0',
  port: parseInt(process.env.MCP_PORT || '3001'),
  host: process.env.MCP_HOST || '0.0.0.0',
  websocketPort: parseInt(process.env.MCP_WS_PORT || '3002'),
  logLevel: process.env.LOG_LEVEL || 'info',
  maxConcurrentRequests: parseInt(process.env.MAX_CONCURRENT_REQUESTS || '10'),
  requestTimeout: parseInt(process.env.REQUEST_TIMEOUT || '120000'),
};

export const CONTEXT_CONFIG = {
  maxContextMaterials: 50,
  maxMaterialSize: 10 * 1024 * 1024, // 10MB
  supportedMaterialTypes: ['document', 'video', 'audio', 'pdf', 'text', 'link'],
  maxContextLength: 150000, // tokens
  chunkSize: 4000,
  chunkOverlap: 200,
};