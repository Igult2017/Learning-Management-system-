import type { Metadata } from 'next';
import StudentShell from '@/components/StudentShell';
import '../student.css';

export const metadata: Metadata = {
  title: 'Student Portal | INTLS',
};

export default function DashboardLayout({ children }: { children: React.ReactNode }) {
  return <StudentShell>{children}</StudentShell>;
}