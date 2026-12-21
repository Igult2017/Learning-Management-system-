import { NextRequest, NextResponse } from 'next/server';
import { getServerSession } from 'next-auth';
import { authOptions } from '@/lib/auth';

// Mock data for development - replace with actual database query
const mockDeadlines = [
  {
    id: '1',
    title: 'Assignment 1: Variables and Data Types',
    description: 'Complete exercises 1-10 from Chapter 2',
    deadline_type: 'Assignment',
    course_name: 'CS 101: Introduction to Computer Science',
    due_date: new Date(Date.now() + 2 * 24 * 60 * 60 * 1000).toISOString(),
    is_active: true,
    reminder_schedule: [
      { before_minutes: 24 * 60, notification_type: 'DeadlineReminder', is_sent: false },
      { before_minutes: 60, notification_type: 'DeadlineReminder', is_sent: false },
    ],
  },
  {
    id: '2',
    title: 'Midterm Examination',
    description: 'Covers Chapters 1-5',
    deadline_type: 'Examination',
    course_name: 'MATH 201: Calculus II',
    due_date: new Date(Date.now() + 5 * 24 * 60 * 60 * 1000).toISOString(),
    is_active: true,
    reminder_schedule: [
      { before_minutes: 24 * 60, notification_type: 'DeadlineReminder', is_sent: false },
      { before_minutes: 15, notification_type: 'DeadlineReminder', is_sent: false },
    ],
  },
  {
    id: '3',
    title: 'Quiz 3: Integration Techniques',
    description: 'Timed quiz - 30 minutes',
    deadline_type: 'Quiz',
    course_name: 'MATH 201: Calculus II',
    due_date: new Date(Date.now() + 1 * 24 * 60 * 60 * 1000).toISOString(),
    is_active: true,
    reminder_schedule: [
      { before_minutes: 60, notification_type: 'DeadlineReminder', is_sent: false },
    ],
  },
  {
    id: '4',
    title: 'Final Project Proposal',
    description: 'Submit project proposal document',
    deadline_type: 'Assignment',
    course_name: 'CS 101: Introduction to Computer Science',
    due_date: new Date(Date.now() - 1 * 24 * 60 * 60 * 1000).toISOString(),
    is_active: true,
    reminder_schedule: [
      { before_minutes: 24 * 60, notification_type: 'DeadlineReminder', is_sent: true },
    ],
  },
  {
    id: '5',
    title: 'Weekly Quiz 5',
    description: 'Arrays and Loops',
    deadline_type: 'Quiz',
    course_name: 'CS 101: Introduction to Computer Science',
    due_date: new Date(Date.now() + 7 * 24 * 60 * 60 * 1000).toISOString(),
    is_active: true,
    reminder_schedule: [
      { before_minutes: 15, notification_type: 'DeadlineReminder', is_sent: false },
    ],
  },
];

export async function GET(request: NextRequest) {
  try {
    // In production, get user from session
    // const session = await getServerSession(authOptions);
    // const userId = session?.user?.id;
    
    const { searchParams } = new URL(request.url);
    const days = parseInt(searchParams.get('days') || '30', 10);
    
    // Filter deadlines within the specified days
    const cutoffDate = new Date();
    cutoffDate.setDate(cutoffDate.getDate() + days);
    
    const filteredDeadlines = mockDeadlines
      .filter(d => new Date(d.due_date) <= cutoffDate && d.is_active)
      .sort((a, b) => new Date(a.due_date).getTime() - new Date(b.due_date).getTime());
    
    return NextResponse.json({
      success: true,
      data: filteredDeadlines,
    });
  } catch (error) {
    console.error('Error fetching upcoming deadlines:', error);
    return NextResponse.json(
      { success: false, error: 'Failed to fetch deadlines' },
      { status: 500 }
    );
  }
}