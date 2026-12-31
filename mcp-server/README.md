# LMS MCP Server

Model Context Protocol Server for LMS AI Integration

## Overview

This MCP server provides AI integration for the LMS with intelligent provider routing:

- **Claude (Anthropic)**: Assignments, Classes, Courses, Lesson Plans, Bulk Marking, Summaries, Lesson Plans
- **Gemini (Google)**: Questions ONLY (Multiple Choice, Essay, Short Answer, True/False, Fill-in-blank)

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      MCP Server                              │
├─────────────────────────────────────────────────────────────┤
│  Task Router                                                 │
│  ├── generate_assignment ──────► Claude                      │
│  ├── generate_class ──────────► Claude                       │
│  ├── generate_course ─────────► Claude                       │
│  ├── generate_questions ──────► Gemini (ONLY)               │
│  ├── generate_practice ───────► Gemini (preferred)          │
│  ├── bulk_mark ───────────────► Claude                       │
│  ├── summarize_material ──────► Claude                       │
│  └── create_lesson_plan ──────► Claude                       │
└─────────────────────────────────────────────────────────────┘
```

## Setup

```bash
cd mcp-server
npm install
cp .env.example .env
# Edit .env with your API keys
npm run build
npm start
```

## Configuration

Required environment variables:
- `CLAUDE_API_KEY` - Anthropic API key (required for assignments/classes)
- `GEMINI_API_KEY` - Google Gemini API key (required for questions)
- `OPENAI_API_KEY` - Optional fallback

## API Endpoints

### HTTP API
- `POST /api/ai/execute` - Execute AI task
- `GET /api/tools` - List available tools
- `GET /api/resources` - List available resources
- `GET /api/providers` - Provider info and routing
- `POST /api/context/build` - Build context for task

### WebSocket
- `ws://localhost:3002` - MCP protocol over WebSocket

## Available Tools

| Tool | Provider | Description |
|------|----------|-------------|
| `generate_assignment` | Claude | Create assignments with questions, rubric, scheduling |
| `generate_class` | Claude | Create class/lesson plans |
| `generate_course` | Claude | Create full course with weekly structure |
| `generate_questions` | **Gemini** | MCQ, essay, short answer, true/false, fill-in-blank |
| `generate_practice` | Gemini | Practice exercises with solutions |
| `bulk_mark` | Claude | Bulk grade submissions with feedback |
| `summarize_material` | Claude | Summarize course materials |
| `create_lesson_plan` | Claude | Detailed lesson plans |

## Usage Examples

### Generate Assignment (Claude)
```javascript
const response = await fetch('http://localhost:3001/api/ai/execute', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    taskType: 'generate_assignment',
    provider: 'claude',
    courseId: 'course-123',
    parameters: {
      title: 'Week 5 Assignment: React Components',
      description: 'Create a React component library',
      type: 'project',
      maxScore: 100,
      weight: 20,
      dueDate: '2025-02-15T23:59:00Z',
      questions: [
        { type: 'essay', prompt: 'Explain React component lifecycle' },
        { type: 'file_upload', prompt: 'Submit your component library' }
      ]
    },
    userId: 'instructor-123',
    courseId: 'course-123'
  }
});
```

### Generate Questions (Gemini - ONLY)
```javascript
const response = await fetch('http://localhost:3001/api/ai/execute', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    taskType: 'generate_questions',
    provider: 'gemini',  // REQUIRED for questions
    courseId: 'course-123',
    parameters: {
      topic: 'React Hooks',
      count: 10,
      types: ['multiple_choice', 'short_answer'],
      difficulty: 'medium',
      bloomLevel: 'apply'
    },
    userId: 'instructor-123',
    courseId: 'course-123'
  }
});
```

### Bulk Mark Submissions (Claude)
```javascript
const response = await fetch('http://localhost:3001/api/ai/execute', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    taskType: 'bulk_mark',
    provider: 'claude',
    courseId: 'course-123',
    parameters: {
      assignmentId: 'assignment-123',
      submissions: [
        { submissionId: 'sub-1', studentId: 'student-1', content: '...' },
        { submissionId: 'sub-2', studentId: 'student-2', content: '...' }
      ],
      rubric: {
        criteria: [
          { name: 'Correctness', weight: 0.5, description: 'Code works correctly' },
          { name: 'Code Quality', weight: 0.3, description: 'Clean, readable code' },
          { name: 'Documentation', weight: 0.2, description: 'Comments and docs' }
        ],
        maxScore: 100
      },
      provideFeedback: true
    },
    userId: 'instructor-123',
    courseId: 'course-123'
  }
});
```

## WebSocket Protocol

```javascript
const ws = new WebSocket('ws://localhost:3002');

ws.onopen = () => {
  // Execute task
  ws.send(JSON.stringify({
    id: 'req-1',
    method: 'execute',
    params: {
      taskType: 'generate_questions',
      provider: 'gemini',
      courseId: 'course-123',
      parameters: { topic: 'React Hooks', count: 5 }
    }
  });
});

ws.onmessage = (event) => {
  const response = JSON.parse(event.data);
  console.log(response.result);
};
```

## Routing Rules

| Task | Provider | Reason |
|------|----------|--------|
| `generate_assignment` | Claude | Complex reasoning, rubric creation |
| `generate_class` | Claude | Lesson planning, pedagogy |
| `generate_course` | Claude | Course design, curriculum |
| `generate_questions` | **Gemini** | Specialized for question generation |
| `generate_practice` | Gemini | Practice exercises |
| `bulk_mark` | Claude | Complex grading reasoning |
| `summarize_material` | Claude | Deep comprehension |
| `create_lesson_plan` | Claude | Pedagogical expertise |

## Integration with LMS

### Instructor Assignment Creation
```typescript
// In instructor assignment creation page
const generateWithAI = async (courseId: string, assignmentData: any) => {
  const response = await fetch('/api/ai/execute', {
    method: 'POST',
    body: JSON.stringify({
      taskType: 'generate_assignment',
      provider: 'claude',  // Auto-selected
      courseId,
      parameters: assignmentData
    })
  });
  return response.json();
}
```

### Student Question Generation
```typescript
// In student practice area
const generatePractice = async (courseId: string, topic: string) => {
  const response = await fetch('/api/ai/execute', {
    method: 'POST',
    body: JSON.stringify({
      taskType: 'generate_practice',
      provider: 'gemini',  // Questions only
      courseId,
      parameters: { topic: 'React Hooks', count: 5 }
    })
  });
  return response.json();
}
```

## Environment Variables

| Variable | Required | Description |
|----------|----------|-------------|
| `CLAUDE_API_KEY` | Yes | Anthropic API key |
| `GEMINI_API_KEY` | Yes | Google Gemini API key |
| `OPENAI_API_KEY` | No | Fallback for questions |
| `MCP_PORT` | No | HTTP port (default: 3001) |
| `MCP_WS_PORT` | No | WebSocket port (default: 3002) |
| `LOG_LEVEL` | No | Log level (default: info) |

## Development

```bash
npm run dev    # Run with ts-node
npm run build  # Compile to dist/
npm start      # Run compiled version
npm test       # Run tests
```

## Security

- API keys stored in environment variables only
- CORS configured for LMS domain
- Request validation on all endpoints
- Rate limiting via MAX_CONCURRENT_REQUESTS
- Request timeout via REQUEST_TIMEOUT