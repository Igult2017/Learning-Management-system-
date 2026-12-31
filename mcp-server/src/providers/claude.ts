/**
 * Claude Provider Implementation
 * Used for: assignments, classes, courses, lesson plans, bulk marking, summaries
 */

import Anthropic from '@anthropic-ai/sdk';
import { ProviderConfig, AIRequest, AIResponse, CourseContext, AITaskType } from '../types';

export class ClaudeProvider {
  private client: Anthropic;
  private config: any;

  constructor(config: any) {
    this.config = config;
    this.client = new Anthropic({
      apiKey: config.apiKey,
    });
  }

  async execute(request: AIRequest): Promise<AIResponse> {
    const startTime = Date.now();
    
    try {
      const systemPrompt = this.buildSystemPrompt(request.taskType, request.context);
      const userPrompt = this.buildUserPrompt(request.taskType, request.parameters, request.context);

      const response = await this.client.messages.create({
        model: this.config.model,
        max_tokens: this.config.maxTokens,
        temperature: this.config.temperature,
        system: systemPrompt,
        messages: [
          { role: 'user', content: userPrompt }
        ],
      });

      const content = response.content[0].type === 'text' ? response.content[0].text : '';
      const tokensUsed = response.usage?.input_tokens + response.usage?.output_tokens || 0;

      return {
        success: true,
        provider: 'claude',
        data: this.parseResponse(request.taskType, content),
        tokensUsed,
        cost: this.estimateCost(tokensUsed),
      };
    } catch (error: any) {
      return {
        success: false,
        provider: 'claude',
        data: null,
        error: error.message,
      };
    }
  }

  private buildSystemPrompt(taskType: string, context: CourseContext): string {
    const basePrompt = `You are an expert educational AI assistant integrated into a Learning Management System. 
You have access to the full course context including syllabus, materials, assignments, and course structure.
Current Course: ${context.courseName} (${context.courseCode})
Description: ${context.description || 'No description provided'}

Learning Objectives:
${context.learningObjectives?.map((obj, i) => `${i + 1}. ${obj}`).join('\n') || 'Not specified'}

Course Materials Available: ${context.materials.length} items
Assignments: ${context.assignments?.length || 0}
Weeks: ${context.weeks?.length || 0}`;

    const taskPrompts: Record<string, string> = {
      generate_assignment: `Create a comprehensive assignment with:
- Clear title and description
- Detailed instructions
- Learning objectives alignment
- Rubric with criteria and point values
- Question types appropriate for the content
- Appropriate difficulty level
- Time estimates
- Submission requirements`,
      
      generate_class: `Create a comprehensive class/lesson plan with:
- Clear learning objectives
- Detailed lesson outline with timing
- Teaching activities and methods
- Required materials and resources
- Assessment strategies
- Differentiation strategies
- Homework/follow-up assignments`,
      
      generate_course: `Create a comprehensive course design with:
- Course description and objectives
- Weekly breakdown with topics
- Learning objectives per week
- Assessment strategy
- Required materials and textbooks
- Prerequisites
- Grading scheme`,
      
      generate_practice: `Create practice exercises with:
- Clear instructions
- Step-by-step guidance
- Sample solutions
- Common mistakes to avoid
- Extension activities
- Difficulty progression`,
      
      bulk_mark: `Grade student submissions with:
- Detailed feedback per criterion
- Constructive comments
- Score justification
- Improvement suggestions
- Confidence score (0-1)`,
      
      summarize_material: `Provide a concise summary with:
- Key concepts and themes
- Important details
- Connections to learning objectives
- Study guide format`,
      
      create_lesson_plan: `Create a detailed lesson plan with:
- Learning objectives (Bloom's taxonomy)
- Materials needed
- Step-by-step procedure
- Time allocation
- Assessment methods
- Differentiation strategies
- Homework/extension`,
    };

    return `${basePrompt}\n\nTask: ${taskPrompts[request.taskType] || 'Assist with educational content creation.'}\n\nProvide output in structured JSON format when appropriate.`;
  }

  private buildUserPrompt(taskType: string, parameters: any, context: CourseContext): string {
    let prompt = `Course Context: ${JSON.stringify({
      courseName: context.courseName,
      courseCode: context.courseCode,
      description: context.description,
      learningObjectives: context.learningObjectives,
      materialsCount: context.materials.length,
      assignmentsCount: context.assignments?.length || 0,
    }, null, 2)}\n\n`;

    prompt += `Parameters: ${JSON.stringify(parameters, null, 2)}\n\n`;

    // Add relevant materials as context
    if (context.materials.length > 0) {
      prompt += `\nRelevant Course Materials:\n`;
      context.materials.slice(0, 10).forEach((mat, i) => {
        prompt += `${i + 1}. ${material.title} (${material.type}): ${material.content?.substring(0, 500) || material.url || 'No content preview'}\n`;
      });
    }

    // Add relevant assignments
    if (context.assignments && context.assignments.length > 0) {
      prompt += `\nExisting Assignments:\n`;
      context.assignments.forEach((a, i) => {
        prompt += `${i + 1}. ${a.title} (${a.type}) - Due: ${a.dueDate || 'TBD'} - ${a.maxScore} pts\n`;
      });
    }

    return prompt;
  }

  private parseResponse(taskType: string, content: string): any {
    try {
      // Try to extract JSON from response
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
    // Approximate cost for Claude 3.5 Sonnet
    // $3 per million input tokens, $15 per million output tokens
    const inputCost = tokens * 0.5 * 3 / 1000000;
    const outputCost = tokens * 0.5 * 15 / 1000000;
    return Math.round((inputCost + outputCost) * 10000) / 10000;
  }

  isTaskSupported(taskType: string): boolean {
    const supportedTasks = [
      'generate_assignment',
      'generate_class',
      'generate_course',
      'generate_practice',
      'bulk_mark',
      'summarize_material',
      'create_lesson_plan',
    ];
    return supportedTasks.includes(taskType);
  }
}