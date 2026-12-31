"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  listInstructorCourses,
  listInstructorAssignments,
  InstructorCourse,
  InstructorAssignment,
} from "@/lib/api";

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    draft: "badge-secondary",
    published: "badge-success",
    closed: "badge-warning",
    archived: "badge-default",
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function InstructorAssignmentsPage() {
  const [courses, setCourses] = useState<InstructorCourse[]>([]);
  const [assignments, setAssignments] = useState<InstructorAssignment[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedCourse, setSelectedCourse] = useState<string>("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadData();
  }, []);

  useEffect(() => {
    if (selectedCourse) {
      loadAssignments();
    } else {
      setAssignments([]);
    }
  }, [selectedCourse]);

  const loadData = async () => {
    try {
      const coursesRes = await listInstructorCourses(1, 50);
      setCourses(coursesRes.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load courses");
    } finally {
      setLoading(false);
    }
  };

  const loadAssignments = async () => {
    if (!selectedCourse) {
      setAssignments([]);
      return;
    }
    try {
      const assignmentsRes = await listInstructorAssignments(selectedCourse, 1, 50);
      setAssignments(assignmentsRes.data);
    } catch (err: any) {
      setError(err.message || "Failed to load assignments");
    }
  };

  const handleCourseChange = (courseId: string) => {
    setSelectedCourse(courseId);
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Assignments</h1>
          <p>Manage assignments for your courses</p>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Assignments</h1>
          <p>View and manage assignments across your courses</p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/assignments/create" className="btn btn-primary">
            + Create Assignment
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="filter-section">
        <label>Filter by Course:</label>
        <select
          value={selectedCourse}
          onChange={(e) => handleCourseChange(e.target.value)}
          className="form-select"
        >
          <option value="">All Courses</option>
          {courses.map((course) => (
            <option key={course.id} value={course.id}>
              {course.title} ({course.code}) - {course.studentCount} students
            </option>
          ))}
        </select>
      </div>

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Assignment</th>
              <th>Course</th>
              <th>Due Date</th>
              <th>Status</th>
              <th>Submissions</th>
              <th>Graded</th>
              <th>Pending</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {assignments.length === 0 ? (
              <tr>
                <td colSpan={8} className="empty">
                  {selectedCourse ? "No assignments found for this course." : "Select a course to view assignments."}
                </td>
              </tr>
            ) : (
              assignments.map((assignment) => (
                <tr key={assignment.id}>
                  <td>
                    <strong>{assignment.title}</strong>
                    <p className="text-sm text-gray-500">{assignment.description?.substring(0, 80)}...</p>
                  </td>
                  <td>{assignment.course_name}</td>
                  <td>{new Date(assignment.due_date).toLocaleDateString()}</td>
                  <td><StatusBadge status={assignment.status} /></td>
                  <td>{assignment.submission_count}</td>
                  <td>{assignment.graded_count}</td>
                  <td>{assignment.pending_count}</td>
                  <td className="actions">
                    <Link href={`/instructor/assignments/${assignment.id}`} className="btn btn-sm btn-primary">
                      View
                    </Link>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}