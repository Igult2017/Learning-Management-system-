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
    const basePrompt = `You are an expert educational AI specialized in QUESTION GENERATION, PRACTICE CREATION, AND CONTENT SUMMARIZATION.
You are integrated into a Learning Management System with access to course materials.

Current Course: ${context.courseName} (${context.courseCode})
Description: ${context.description || 'Not provided'}

Learning Objectives:
${context.learningObjectives?.map((obj, i) => `${i + 1}. ${obj}`).join('\n') || 'Not specified'}

Course Materials Available: ${context.materials.length} items
Assignments: ${context.assignments?.length || 0}
Weeks: ${context.weeks?.length || 0}

IMPORTANT: You generate questions, practice exercises, and summaries. You do NOT create assignments, lesson plans, courses, or grade submissions.`;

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
      
      summarize_material: `Summarize course materials with:
- Key concepts and main ideas
- Important definitions and formulas
- Connections to learning objectives
- Structured for easy review
- Format as requested (summary/study_guide/key_points/flashcards)`,
      
      generate_flashcards: `Create flashcards with:
- Question on front, answer on back
- Key concepts and definitions
- Important formulas and facts
- Aligned with learning objectives
- Concise and memorable`,
      
      generate_multiple_choice: `Generate multiple choice questions with:
- Clear stem/question
- 4 options (1 correct, 3 plausible distractors)
- Correct answer indicated
- Explanation for why correct/incorrect
- Aligned with learning objectives`,
      
      generate_true_false: `Generate true/false questions with:
- Clear, unambiguous statements
- Correct answer (True/False)
- Explanation for the answer
- Avoid trivial or trick statements`,
      
      generate_short_answer: `Generate short answer questions with:
- Clear, specific question
- Expected answer/key points
- Grading rubric/key points
- Appropriate difficulty`,
      
      generate_fill_in_blank: `Generate fill-in-the-blank questions with:
- Clear sentence with missing term
- Single correct answer
- Context clues for difficulty
- Key term/concept focus`,
    };

    return `${basePrompt}\n\nTask: ${taskPrompts[taskType] || 'Generate educational content.'}\n\nProvide output in structured JSON format.`;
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
    // Gemini supports questions, practice, summarization, flashcards
    return [
      'generate_questions',
      'generate_practice',
      'summarize_material',
      'generate_flashcards',
      'generate_multiple_choice',
      'generate_true_false',
      'generate_short_answer',
      'generate_fill_in_blank',
    ].includes(taskType);
  }
}