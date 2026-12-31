/**
 * Context Manager for Course Materials
 * Handles retrieval, chunking, and preparation of course materials for AI context
 */

import { CourseContext, CourseMaterial, CourseWeek, AssignmentSummary } from '../types';

export class ContextManager {
  private materialCache: Map<string, CourseMaterial[]> = new Map();
  private contextCache: Map<string, any> = new Map();
  private readonly maxMaterials = 50;
  private readonly maxContextLength = 150000; // tokens

  /**
   * Build full course context from various sources
   */
  async buildCourseContext(courseId: string, userId: string): Promise<any> {
    const cacheKey = `course:${courseId}:${userId}`;
    
    if (this.contextCache.has(cacheKey)) {
      return this.contextCache.get(cacheKey);
    }

    // In production, this would fetch from database
    // For now, return mock structure
    const context = await this.fetchCourseContext(courseId);
    
    this.contextCache.set(cacheKey, context);
    return context;
  }

  /**
   * Fetch course context from database (mock implementation)
   */
  private async fetchCourseContext(courseId: string): Promise<any> {
    // In production, this would query the database
    // For now, return mock data structure
    return {
      courseId,
      courseName: 'Sample Course',
      courseCode: 'CS101',
      description: 'Sample course description',
      learningObjectives: [
        'Understand fundamental concepts',
        'Apply knowledge to solve problems',
        'Communicate effectively about the subject',
      ],
      materials: [],
      assignments: [],
      weeks: [],
    };
  }

  /**
   * Get relevant materials for a specific task
   */
  async getRelevantMaterials(
    courseId: string,
    taskType: string,
    query?: string,
    maxMaterials: number = 10
  ): Promise<any[]> {
    const materials = await this.getCourseMaterials(courseId);
    
    if (!query) {
      return materials.slice(0, maxMaterials);
    }

    // Simple relevance scoring (in production, use embeddings)
    const scored = materials.map(mat => ({
      material: mat,
      score: this.calculateRelevance(mat, query),
    }));

    return scored
      .sort((a, b) => b.score - a.score)
      .slice(0, maxMaterials)
      .map(s => s.material);
  }

  private calculateRelevance(material: any, query: string): number {
    const queryTerms = query.toLowerCase().split(' ');
    const content = `${material.title} ${material.description || ''} ${material.content || ''}`.toLowerCase();
    
    let score = 0;
    queryTerms.forEach(term => {
      if (content.includes(term)) score += 1;
    });
    
    return score;
  }

  /**
   * Get course materials (mock - replace with DB query)
   */
  private async getCourseMaterials(courseId: string): Promise<any[]> {
    // Mock data - replace with actual DB query
    return [
      {
        id: 'mat-1',
        courseId,
        title: 'Week 1: Introduction',
        type: 'pdf',
        content: 'Introduction to course concepts...',
        url: '/materials/week1.pdf',
      },
      {
        id: 'mat-2',
        courseId,
        title: 'Week 2: Core Concepts',
        type: 'video',
        content: 'Video lecture on core concepts...',
        url: '/materials/week2.mp4',
      },
    ];
  }

  /**
   * Build context for specific task
   */
  async buildTaskContext(courseId: string, taskType: string, parameters: any): Promise<any> {
    const context = await this.buildCourseContext('', ''); // userId not needed for mock
    
    // Add task-specific context
    const taskContext = {
      ...context,
      taskType,
      parameters,
      relevantMaterials: await this.getRelevantMaterials(
        context.courseId,
        taskType,
        parameters.query,
        10
      ),
    };

    return taskContext;
  }

  /**
   * Chunk large content for context window management
   */
  chunkContent(content: string, chunkSize: number = 4000, overlap: number = 200): string[] {
    if (content.length <= chunkSize) return [content];

    const chunks: string[] = [];
    let start = 0;

    while (start < content.length) {
      const end = Math.min(start + chunkSize, content.length);
      chunks.push(content.slice(start, end));
      start = end - overlap;
      if (start >= content.length) break;
    }

    return chunks;
  }

  /**
   * Estimate token count for content
   */
  estimateTokens(text: string): number {
    // Rough approximation: 1 token ≈ 4 characters
    return Math.ceil(text.length / 4);
  }

  /**
   * Prepare context for AI request (trim to max tokens)
   */
  prepareContextForRequest(context: any, maxTokens: number = 150000): any {
    const serialized = JSON.stringify(context);
    const estimatedTokens = this.estimateTokens(serialized);

    if (estimatedTokens <= maxTokens) {
      return context;
    }

    // Trim materials first
    const trimmed = { ...context };
    if (trimmed.materials && trimmed.materials.length > 10) {
      trimmed.materials = trimmed.materials.slice(0, 10);
    }
    if (trimmed.assignments && trimmed.assignments.length > 20) {
      trimmed.assignments = trimmed.assignments.slice(0, 20);
    }
    if (trimmed.weeks && trimmed.weeks.length > 15) {
      trimmed.weeks = trimmed.weeks.slice(0, 15);
    }

    return trimmed;
  }

  clearCache(courseId?: string): void {
    if (courseId) {
      this.materialCache.delete(`course:${courseId}`);
      this.contextCache.delete(`course:${courseId}`);
    } else {
      this.materialCache.clear();
      this.contextCache.clear();
    }
  }
}