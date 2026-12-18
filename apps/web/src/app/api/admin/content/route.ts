import { NextRequest, NextResponse } from 'next/server';
import { writeFile } from 'fs/promises';
import { join } from 'path';

export async function GET() {
  // In production, fetch from database/CMS
  return NextResponse.json({ message: 'Content fetched successfully' });
}

export async function POST(request: NextRequest) {
  try {
    const content = await request.json();
    
    // Validate content structure
    if (!content || !content.header || !content.footer || !content.hero || !content.courseSections) {
      return NextResponse.json(
        { error: 'Invalid content structure' },
        { status: 400 }
      );
    }

    // In production, save to database/CMS
    // For now, write to a JSON file
    const filePath = join(process.cwd(), 'apps', 'web', 'src', 'config', 'siteContent.generated.json');
    await writeFile(filePath, JSON.stringify(content, null, 2));

    // In a real app, you would also invalidate cache/CDN here
    
    return NextResponse.json({ 
      success: true, 
      message: 'Content saved successfully',
      timestamp: new Date().toISOString()
    });
  } catch (error) {
    console.error('Failed to save content:', error);
    return NextResponse.json(
      { error: 'Failed to save content' },
      { status: 500 }
    );
  }
}