/**
 * MCP Server - Main Entry Point
 * Model Context Protocol Server for LMS AI Integration
 * Routes: Claude for assignments/classes, Gemini for questions only
 */

import express from 'express';
import { WebSocketServer, WebSocket } from 'ws';
import { createServer } from 'http';
import { ClaudeProvider } from './providers/claude';
import { GeminiProvider } from './providers/gemini';
import { ContextManager } from './context/manager';
import { 
  AIRequest, 
  AIResponse, 
  CourseContext, 
  AITaskType, 
  AIProvider,
  MCPTool,
  MCPResource,
  MCPPrompt 
} from './types';
import { 
  getProviderForTask, 
  isTaskSupportedByProvider,
  PROVIDER_CONFIGS,
  MCP_SERVER_CONFIG 
} from './config';
import { ContextManager } from './context/manager';
import { ClaudeProvider } from './providers/claude';
import { GeminiProvider } from './providers/gemini';

interface MCPMessage {
  id: string;
  method: string;
  params: any;
}

interface MCPResponse {
  id: string;
  result?: any;
  error?: { code: number; message: string };
}

export class MCPServer {
  private app: express.Application;
  private server: any;
  private wss: WebSocketServer;
  private claude: ClaudeProvider;
  private gemini: GeminiProvider;
  private contextManager: ContextManager;
  private connectedClients: Map<string, WebSocket> = new Map();

  constructor() {
    this.app = express();
    this.server = createServer(this.app);
    this.wss = new WebSocketServer({ server: this.server });
    this.contextManager = new ContextManager();
    this.claude = new ClaudeProvider(PROVIDER_CONFIGS.claude);
    this.gemini = new GeminiProvider(PROVIDER_CONFIGS.gemini);

    this.setupMiddleware();
    this.setupRoutes();
    this.setupWebSocket();
  }

  private setupMiddleware(): void {
    this.app.use(express.json({ limit: '50mb' }));
    this.app.use(express.urlencoded({ extended: true, limit: '50mb' }));
    
    // CORS
    this.app.use((req, res, next) => {
      res.header('Access-Control-Allow-Origin', '*');
      res.header('Access-Control-Allow-Methods', 'GET, POST, PUT, DELETE, OPTIONS');
      res.header('Access-Control-Allow-Headers', 'Content-Type, Authorization');
      next();
    });
  }

  private setupRoutes(): void {
    // Health check
    this.app.get('/health', (req, res) => {
      res.json({ 
        status: 'ok', 
        service: 'lms-mcp-server',
        version: '1.0.0',
        providers: ['claude', 'gemini'],
      });
    });

    // Main AI execution endpoint
    this.app.post('/api/ai/execute', async (req, res) => {
      try {
        const request: AIRequest = req.body;
        const response = await this.executeAIRequest(request);
        res.json(response);
      } catch (error: any) {
        res.status(500).json({
          success: false,
          error: error.message,
        });
      }
    });

    // Get available tools
    this.app.get('/api/tools', (req, res) => {
      res.json(this.getAvailableTools());
    });

    // Get available resources
    this.app.get('/api/resources', (req, res) => {
      res.json(this.getAvailableResources());
    });

    // Get available prompts
    this.app.get('/api/prompts', (req, res) => {
      res.json(this.getAvailablePrompts());
    });

    // Provider info
    this.app.get('/api/providers', (req, res) => {
      res.json({
        providers: Object.keys(PROVIDER_CONFIGS).map(key => ({
          name: key,
          config: PROVIDER_CONFIGS[key as any],
        })),
        routing: {
          default: 'claude',
          questionsOnly: 'gemini',
          taskMapping: {
            generate_assignment: 'claude',
            generate_class: 'claude',
            generate_course: 'claude',
            generate_questions: 'gemini',
            generate_practice: 'gemini',
            bulk_mark: 'claude',
            summarize_material: 'claude',
            create_lesson_plan: 'claude',
          },
        },
      });
    });

    // Context management
    this.app.post('/api/context/build', async (req, res) => {
      try {
        const { courseId, taskType, parameters } = req.body;
        const context = await this.contextManager.buildTaskContext(courseId, taskType, parameters);
        res.json({ success: true, context });
      } catch (error: any) {
        res.status(500).json({ success: false, error: error.message });
      }
    });

    // List available models
    this.app.get('/api/models', (req, res) => {
      res.json({
        claude: {
          name: 'Claude 3.5 Sonnet',
          provider: 'claude',
          capabilities: PROVIDER_CONFIGS.claude.capabilities,
          maxTokens: PROVIDER_CONFIGS.claude.maxTokens,
        },
        gemini: {
          name: 'Gemini 1.5 Pro',
          provider: 'gemini',
          capabilities: PROVIDER_CONFIGS.gemini.capabilities,
          maxTokens: PROVIDER_CONFIGS.gemini.maxTokens,
        },
      });
    });
  }

  private setupWebSocket(): void {
    this.wss.on('connection', (ws: WebSocket, req) => {
      const clientId = this.generateClientId();
      this.connectedClients.set(clientId, ws);
      console.log(`Client connected: ${clientId} (${this.connectedClients.size} total)`);

      ws.on('message', async (data) => {
        try {
          const message: MCPMessage = JSON.parse(data.toString());
          await this.handleMessage(clientId, message);
        } catch (error) {
          this.sendError(clientId, -32700, 'Parse error');
        }
      });

      ws.on('close', () => {
        this.connectedClients.delete(clientId);
        console.log(`Client disconnected: ${clientId} (${this.connectedClients.size} total)`);
      });

      // Send welcome message
      this.sendResponse(clientId, {
        id: 'welcome',
        result: {
          message: 'Connected to LMS MCP Server',
          version: '1.0.0',
          providers: ['claude', 'gemini'],
        },
      });
    });
  }

  private async handleMessage(clientId: string, message: MCPMessage): Promise<void> {
    switch (message.method) {
      case 'execute':
        await this.handleExecute(clientId, message);
        break;
      case 'tools/list':
        this.sendResponse(clientId, {
          id: message.id,
          result: { tools: this.getAvailableTools() },
        });
        break;
      case 'resources/list':
        this.sendResponse(clientId, {
          id: message.id,
          result: { resources: this.getAvailableResources() },
        });
        break;
      case 'prompts/list':
        this.sendResponse(clientId, {
          id: message.id,
          result: { prompts: this.getAvailablePrompts() },
        });
        break;
      case 'context/build':
        try {
          const context = await this.contextManager.buildTaskContext(
            message.params.courseId,
            message.params.taskType,
            message.params.parameters
          );
          this.sendResponse(clientId, {
            id: message.id,
            result: { context },
          });
        } catch (error: any) {
          this.sendError(clientId, -32603, error.message);
        }
        break;
      default:
        this.sendError(clientId, -32601, `Method not found: ${message.method}`);
    }
  }

  private async handleExecute(clientId: string, message: MCPMessage): Promise<void> {
    try {
      const request = message.params as any;
      
      // Validate request
      if (!request.taskType) {
        this.sendError(clientId, -32602, 'Missing taskType');
        return;
      }

      // Determine provider
      const provider = request.provider || getProviderForTask(request.taskType);
      
      // Validate provider supports task
      if (!isTaskSupportedByProvider(request.taskType, provider)) {
        this.sendError(clientId, -32602, 
          `Provider ${provider} does not support task ${request.taskType}. ` +
          `Use ${getProviderForTask(request.taskType)} for this task.`
        );
        return;
      }

      // Build context
      const context = await this.contextManager.buildTaskContext(
        request.courseId,
        request.taskType,
        request.parameters
      );

      // Execute
      const requestObj = {
        taskType: request.taskType,
        provider,
        context,
        parameters: request.parameters,
        userId: request.userId,
        courseId: request.courseId,
      };

      const response = await this.executeAIRequest({
        ...requestObj,
        provider,
      });

      this.sendResponse(clientId, {
        id: message.id,
        result: response,
      });
    } catch (error: any) {
      this.sendError(clientId, -32603, error.message);
    }
  }

  private async executeAIRequest(request: AIRequest): Promise<AIResponse> {
    const provider = request.provider || getProviderForTask(request.taskType);
    
    // Validate provider supports task
    if (!isTaskSupportedByProvider(request.taskType, provider)) {
      return {
        success: false,
        provider,
        data: null,
        error: `Provider ${provider} does not support task ${request.taskType}. Use ${getProviderForTask(request.taskType)}.`,
      };
    }

    // Build context
    const context = await this.contextManager.buildTaskContext(
      request.courseId,
      request.taskType,
      request.parameters
    );

    const requestWithContext: AIRequest = {
      ...request,
      context,
    };

    // Route to appropriate provider
    switch (provider) {
      case 'claude':
        return this.claude.execute({ ...requestWithContext, provider: 'claude' });
      case 'gemini':
        return this.gemini.execute({ ...requestWithContext, provider: 'gemini' });
      default:
        return {
          success: false,
          provider,
          data: null,
          error: `Unknown provider: ${provider}`,
        };
    }
  }

  private getAvailableTools(): MCPTool[] {
    return [
      {
        name: 'generate_assignment',
        description: 'Create a comprehensive assignment with questions, rubric, and scheduling',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            title: { type: 'string' },
            description: { type: 'string' },
            type: { type: 'string', enum: ['essay', 'quiz', 'exam', 'project', 'homework'] },
            maxScore: { type: 'number' },
            weight: { type: 'number' },
            dueDate: { type: 'string' },
            questions: { type: 'array' },
            autoOpenDate: { type: 'string' },
            autoCloseDate: { type: 'string' },
          },
          required: ['courseId', 'title', 'description', 'type', 'maxScore', 'dueDate'],
        },
        handler: async (args) => {
          const response = await this.executeAIRequest({
            taskType: 'generate_assignment',
            provider: 'claude',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
          return response;
        },
      },
      {
        name: 'generate_class',
        description: 'Create a comprehensive class/lesson plan with objectives, activities, and assessments',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            weekNumber: { type: 'number' },
            title: { type: 'string' },
            learningObjectives: { type: 'array', items: { type: 'string' } },
            duration: { type: 'number' },
            materials: { type: 'array', items: { type: 'string' } },
          },
          required: ['courseId', 'weekNumber', 'title'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_class',
            provider: 'claude',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_course',
        description: 'Create a comprehensive course with weekly structure, assignments, and assessments',
        inputSchema: {
          type: 'object',
          properties: {
            title: { type: 'string' },
            code: { type: 'string' },
            description: { type: 'string' },
            credits: { type: 'number' },
            weeks: { type: 'number' },
            learningObjectives: { type: 'array', items: { type: 'string' } },
            prerequisites: { type: 'array', items: { type: 'string' } },
          },
          required: ['title', 'code', 'description', 'weeks'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_course',
            provider: 'claude',
            courseId: '',
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_questions',
        description: 'Generate questions (MCQ, essay, short answer, etc.) from course materials - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 50 },
            types: { 
              type: 'array', 
              items: { 
                type: 'string', 
                enum: ['multiple_choice', 'essay', 'short_answer', 'true_false', 'fill_in_blank'] 
              } 
            },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
            bloomLevel: { type: 'string', enum: ['remember', 'understand', 'apply', 'analyze', 'evaluate', 'create'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_questions',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_practice',
        description: 'Generate practice exercises with solutions - GEMINI or CLAUDE',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 20 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
            includeSolutions: { type: 'boolean' },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_practice',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'bulk_mark',
        description: 'Bulk grade student submissions with AI - CLAUDE ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            assignmentId: { type: 'string' },
            submissions: {
              type: 'array',
              items: {
                type: 'object',
                properties: {
                  submissionId: { type: 'string' },
                  studentId: { type: 'string' },
                  content: { type: 'string' },
                  files: { type: 'array', items: { type: 'string' } },
                },
                required: ['submissionId', 'studentId', 'content'],
              },
            },
            rubric: {
              type: 'object',
              properties: {
                criteria: { type: 'array', items: { type: 'object' } },
                maxScore: { type: 'number' },
              },
            },
            provideFeedback: { type: 'boolean' },
          },
          required: ['assignmentId', 'submissions', 'rubric'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'bulk_mark',
            provider: 'claude',
            courseId: '',
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'summarize_material',
        description: 'Summarize course materials - GEMINI (preferred) or CLAUDE',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            materialIds: { type: 'array', items: { type: 'string' } },
            focus: { type: 'string' },
            format: { type: 'string', enum: ['summary', 'study_guide', 'key_points', 'flashcards'] },
          },
          required: ['courseId'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'summarize_material',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_flashcards',
        description: 'Generate flashcards from course materials - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 100 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_flashcards',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_multiple_choice',
        description: 'Generate multiple choice questions - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 100 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
            bloomLevel: { type: 'string', enum: ['remember', 'understand', 'apply', 'analyze', 'evaluate', 'create'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_multiple_choice',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_true_false',
        description: 'Generate true/false questions - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 100 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_true_false',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_short_answer',
        description: 'Generate short answer questions - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 100 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_short_answer',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'generate_fill_in_blank',
        description: 'Generate fill-in-the-blank questions - GEMINI ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            topic: { type: 'string' },
            count: { type: 'number', minimum: 1, maximum: 100 },
            difficulty: { type: 'string', enum: ['easy', 'medium', 'hard'] },
          },
          required: ['courseId', 'topic', 'count'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'generate_fill_in_blank',
            provider: 'gemini',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
      {
        name: 'create_lesson_plan',
        description: 'Create detailed lesson plan with objectives, activities, assessments - CLAUDE ONLY',
        inputSchema: {
          type: 'object',
          properties: {
            courseId: { type: 'string' },
            weekNumber: { type: 'number' },
            title: { type: 'string' },
            duration: { type: 'number' },
            learningObjectives: { type: 'array', items: { type: 'string' } },
            materials: { type: 'array', items: { type: 'string' } },
          },
          required: ['courseId', 'weekNumber', 'title'],
        },
        handler: async (args) => {
          return this.executeAIRequest({
            taskType: 'create_lesson_plan',
            provider: 'claude',
            courseId: args.courseId,
            parameters: args,
            userId: 'system',
          });
        },
      },
    ];
  }

  private getAvailableResources(): any[] {
    return [
      {
        uri: 'course://{courseId}/materials',
        name: 'Course Materials',
        description: 'All materials for a course',
        mimeType: 'application/json',
      },
      {
        uri: 'course://{courseId}/assignments',
        name: 'Course Assignments',
        description: 'All assignments for a course',
        mimeType: 'application/json',
      },
      {
        uri: 'course://{courseId}/weeks',
        name: 'Course Weeks',
        description: 'Weekly structure for a course',
        mimeType: 'application/json',
      },
      {
        uri: 'course://{courseId}/context',
        name: 'Full Course Context',
        description: 'Complete course context for AI',
        mimeType: 'application/json',
      },
    ];
  }

  private getAvailablePrompts(): any[] {
    return [
      {
        name: 'create_assignment_prompt',
        description: 'Generate assignment creation prompt with course context',
        arguments: [
          { name: 'courseId', description: 'Course ID', required: true },
          { name: 'topic', description: 'Assignment topic', required: true },
          { name: 'type', description: 'Assignment type', required: true },
        ],
      },
      {
        name: 'generate_questions_prompt',
        description: 'Generate questions prompt for Gemini',
        arguments: [
          { name: 'courseId', description: 'Course ID', required: true },
          { name: 'topic', description: 'Question topic', required: true },
          { name: 'count', description: 'Number of questions', required: true },
        ],
      },
      {
        name: 'bulk_mark_prompt',
        description: 'Bulk marking prompt for Claude',
        arguments: [
          { name: 'assignmentId', description: 'Assignment ID', required: true },
          { name: 'rubric', description: 'Grading rubric', required: true },
        ],
      },
    ];
  }

  private generateClientId(): string {
    return `client_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
  }

  private sendResponse(clientId: string, response: MCPResponse): void {
    const ws = this.connectedClients.get(clientId);
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(response));
    }
  }

  private sendError(clientId: string, code: number, message: string): void {
    this.sendResponse(clientId, {
      id: 'error',
      error: { code, message },
    });
  }

  async start(): Promise<void> {
    return new Promise((resolve) => {
      this.server.listen(MCP_SERVER_CONFIG.port, MCP_SERVER_CONFIG.host, () => {
        console.log(`MCP Server running on http://${MCP_SERVER_CONFIG.host}:${MCP_SERVER_CONFIG.port}`);
        console.log(`WebSocket server on ws://${MCP_SERVER_CONFIG.host}:${MCP_SERVER_CONFIG.websocketPort}`);
        console.log('Providers: Claude (assignments/classes), Gemini (questions only)');
        resolve();
      });
    });
  }

  async stop(): Promise<void> {
    this.wss.close();
    this.server.close();
  }
}

// Start server if run directly
if (require.main === module) {
  const server = new MCPServer();
  server.start().catch(console.error);
  
  process.on('SIGINT', async () => {
    console.log('Shutting down...');
    await server.stop();
    process.exit(0);
  });
}

export { MCPServer };