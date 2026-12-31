/**
 * LMS MCP Server - Entry Point
 * Model Context Protocol Server for LMS AI Integration
 * Routes: Claude for assignments/classes, Gemini for questions only
 */

import { MCPServer } from './server';
import { config } from 'dotenv';

// Load environment variables
config();

async function main() {
  try {
    const server = new MCPServer();
    await server.start();
    
    console.log('MCP Server started successfully');
    console.log('Claude: Assignments, Classes, Courses, Lesson Plans, Bulk Marking, Summaries');
    console.log('Gemini: Questions Only (MCQ, Essay, Short Answer, True/False, Fill-in-blank)');
    
  } catch (error) {
    console.error('Failed to start MCP Server:', error);
    process.exit(1);
  }
}

// Handle graceful shutdown
process.on('SIGINT', async () => {
  console.log('\nShutting down gracefully...');
  process.exit(0);
});

process.on('SIGTERM', async () => {
  console.log('\nShutting down gracefully...');
  process.exit(0);
});

main();

export * from './types';
export * from './config';
export * from './context/manager';
export * from './providers/claude';
export * from './providers/gemini';
export * from './server';