/**
 * Gemini Provider Implementation
 * Used ONLY for: generate_questions, generate_practice
 * NOT for: assignments, classes, courses, lesson plans, bulk marking
 */

import { GoogleGenerativeAI, GenerativeModel } from '@google/generative-ai';
import { ProviderConfig, AIRequest, AIResponse, CourseContext, AITaskType } from '../types';

export class GeminiProvider {
  private client: GoogleGenerativeAI;
  private model: GenerativeModel;
  private config: any;

  constructor(config: any) {
    this.config = config;
    this.client = new GoogleGenerativeAI(config.apiKey);
    this.model = this.client.getGenerativeModel({
      model: config.model,
      generationConfig: {
        maxOutputTokens: config.maxTokens,
        temperature: config.temperature,
      },
    });
  }

  async execute(request: AIRequest): Promise<any> {
    const startTime = Date.now();

    // Enforce: Gemini ONLY for questions
    if (!this.isTaskSupported(request.taskType)) {
      return {
        success: false,
        provider: 'gemini',
        data: null,
        error: `Gemini provider only supports question generation. Task '${request.taskType}' requires Claude provider.`,
      };
    }

    try {
      const systemPrompt = this.buildSystemPrompt(request.taskType, request.context);
      const userPrompt = this.buildUserPrompt(request.taskType, request.parameters, request.context);

      const prompt = `${systemPrompt}\n\n${userPrompt}`;

      const result = await this.model.generateContent(prompt);
      const response = result.response;
      const content = response.text();

      // Estimate tokens (rough approximation)
      const tokensUsed = Math.ceil((systemPrompt.length + userPrompt.length + content.length) / 4);

      return {
        success: true,
        provider: 'gemini',
        data: this.parseResponse(request.taskType, content),
        tokensUsed,
        cost: this.estimateCost(tokensUsed),
      };
    } catch (error: any) {
      return {
        success: false,
        provider: 'gemini',
        data: null,
        error: error.message,
      };
    }
  }

  private buildSystemPrompt(taskType: string, context: any): string {
    const basePrompt = `You are an expert educational AI specialized in QUESTION GENERATION ONLY.
You are integrated into a Learning Management System with access to course materials.

Current Course: ${context.courseName} (${context.courseCode})
Description: ${context.description || 'Not provided'}

Learning Objectives:
${context.learningObjectives?.map((obj, i) => `${i + 1}. ${obj}`).join('\n') || 'Not specified'}

Course Materials Available: ${context.materials.length} items
Assignments: ${context.assignments?.length || 0}
Weeks: ${context.weeks?.length || 0}

IMPORTANT: You ONLY generate questions. You do NOT create assignments, lesson plans, courses, or grade submissions.`;

    const taskPrompts: Record<string, string> = {
      generate_questions: `Generate high-quality questions with:
- Clear, unambiguous wording
- Appropriate difficulty level
- Alignment with learning objectives
- Correct answers with explanations
- Appropriate distractors for multiple choice
- Variety of question types as requested
- Bloom's taxonomy alignment
- No ambiguous or trick questions`,
      
      generate_practice: `Generate practice exercises with:
- Clear instructions
- Progressive difficulty
- Step-by-step solutions
- Common misconceptions addressed
- Real-world applications
- Self-check opportunities`,
    };

    return `${basePrompt}\n\nTask: ${taskPrompts[taskType] || 'Generate educational questions.'}\n\nProvide output in structured JSON format.`;
  }

  private buildUserPrompt(taskType: string, parameters: any, context: CourseContext): string {
    let prompt = `Course Context:
- Course: ${context.courseName} (${context.courseCode})
- Description: ${context.description || 'Not provided'}
- Learning Objectives: ${context.learningObjectives?.join('; ') || 'Not specified'}
- Materials: ${context.materials.length} items available
- Existing Assignments: ${context.assignments?.length || 0}

Parameters: ${JSON.stringify(parameters, null, 2)}

`;

    // Add relevant materials as context
    if (context.materials.length > 0) {
      prompt += `\nRelevant Course Materials (first 10):\n`;
      context.materials.slice(0, 10).forEach((mat, i) => {
        prompt += `${i + 1}. ${mat.title} (${mat.type}): ${mat.content?.substring(0, 500) || mat.url || 'No content preview'}\n`;
      });
    }

    // Add existing questions for context
    if (context.assignments && context.assignments.length > 0) {
      prompt += `\nExisting Assignments for Context:\n`;
      context.assignments.forEach((a, i) => {
        prompt += `${i + 1}. ${a.title} (${a.type}) - ${a.maxScore} pts\n`;
        if (a.questions) {
          a.questions.forEach((q, qi) => {
            prompt += `  Q${qi + 1}: ${q.text.substring(0, 100)}... (${q.type})\n`;
          });
        }
      });
    }

    return prompt;
  }

  private parseResponse(taskType: string, content: string): any {
    try {
      // Extract JSON from response
      const jsonMatch = content.match(/\{[\s\S]*\}/);
      if (jsonMatch) {
        return JSON.parse(jsonMatch[0]);
      }
      return { content };
    } catch {
      return { content };
    }
  }

  private estimateCost(tokens: number): number {
    // Gemini 1.5 Pro pricing: $3.50 per million input tokens, $10.50 per million output tokens
    const inputCost = tokens * 0.5 * 3.5 / 1000000;
    const outputCost = tokens * 0.5 * 10.5 / 1000000;
    return Math.round((inputCost + outputCost) * 10000) / 10000;
  }

  isTaskSupported(taskType: string): boolean {
    // Gemini ONLY supports question generation
    return ['generate_questions', 'generate_practice'].includes(taskType);
  }
}