"use client";

import { useEffect, useState } from "react";
import {
  listCourses,
  createCourse,
  CourseData,
  CourseCreateData,
} from "@/lib/api";
import Link from "next/link";

export default function CoursesPage() {
  const [courses, setCourses] = useState<CourseData[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<CourseCreateData>({
    title: "",
    code: "",
    description: "",
    credits: "3",
    course_book: "",
    syllabus: "",
    course_outline: "",
    requirements: "",
    pass_points: "60",
    materials: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadCourses();
  }, []);

  const loadCourses = async () => {
    try {
      const res = await listCourses(1, 50);
      setCourses(res.data);
    } catch (err: any) {
      console.error("Failed to load courses:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createCourse({
        title: formData.title,
        code: formData.code,
        description: formData.description,
        credits: parseInt(formData.credits) || 0,
        course_book: formData.course_book,
        syllabus: formData.syllabus,
        course_outline: formData.course_outline,
        requirements: formData.requirements,
        pass_points: parseInt(formData.pass_points) || 0,
        materials: formData.materials.split(",").filter(Boolean),
      });
      setSuccess("Course created successfully!");
      setShowCreate(false);
      setFormData({
        title: "",
        code: "",
        description: "",
        credits: "3",
        course_book: "",
        syllabus: "",
        course_outline: "",
        requirements: "",
        pass_points: "60",
        materials: "",
      });
      loadCourses();
    } catch (err: any) {
      setError(err.message || "Failed to create course");
    }
  };

  const handleChange = (key: keyof CourseCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading courses...</div>;

  return (
    <div className="admin-page courses-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Courses & Subjects</h1>
          <p>Create and manage courses and subjects.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Create Course
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create New Course</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Course Title</label>
                <input
                  type="text"
                  name="title"
                  value={formData.title}
                  onChange={(e) => handleChange("title", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Course Code</label>
                <input
                  type="text"
                  name="code"
                  value={formData.code}
                  onChange={(e) => handleChange("code", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Description</label>
                <textarea
                  name="description"
                  value={formData.description}
                  onChange={(e) => handleChange("description", e.target.value)}
                  rows={3}
                  required
                />
              </div>
              <div className="form-group">
                <label>Credits</label>
                <input
                  type="number"
                  name="credits"
                  value={formData.credits}
                  onChange={(e) => handleChange("credits", e.target.value)}
                  min="1"
                  max="12"
                  required
                />
              </div>
              <div className="form-group">
                <label>Course Book</label>
                <input
                  type="text"
                  name="course_book"
                  value={formData.course_book}
                  onChange={(e) => handleChange("course_book", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Syllabus</label>
                <textarea
                  name="syllabus"
                  value={formData.syllabus}
                  onChange={(e) => handleChange("syllabus", e.target.value)}
                  rows={3}
                />
              </div>
              <div className="form-group">
                <label>Course Outline</label>
                <textarea
                  name="course_outline"
                  value={formData.course_outline}
                  onChange={(e) =>
                    handleChange("course_outline", e.target.value)
                  }
                  rows={3}
                />
              </div>
              <div className="form-group">
                <label>Requirements</label>
                <input
                  type="text"
                  name="requirements"
                  value={formData.requirements}
                  onChange={(e) => handleChange("requirements", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Pass Points</label>
                <input
                  type="number"
                  name="pass_points"
                  value={formData.pass_points}
                  onChange={(e) => handleChange("pass_points", e.target.value)}
                  min="0"
                  max="100"
                />
              </div>
              <div className="form-group">
                <label>Materials (comma-separated)</label>
                <input
                  type="text"
                  name="materials"
                  value={formData.materials}
                  onChange={(e) => handleChange("materials", e.target.value)}
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Create Course
              </button>
              <button
                type="button"
                className="btn btn-outline"
                onClick={() => setShowCreate(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Code</th>
              <th>Name</th>
              <th>Credits</th>
              <th>Status</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {courses.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No courses found.
                </td>
              </tr>
            ) : (
              courses.map((course) => (
                <tr key={course.id}>
                  <td>
                    <span className="course-code">{course.code}</span>
                  </td>
                  <td>{course.title}</td>
                  <td>{course.credits}</td>
                  <td>
                    <span
                      className={`status-badge ${course.status.toLowerCase()}`}
                    >
                      {course.status}
                    </span>
                  </td>
                  <td>
                    <Link
                      href={`/admin/courses/${course.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button className="btn btn-sm btn-outline">Edit</button>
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
