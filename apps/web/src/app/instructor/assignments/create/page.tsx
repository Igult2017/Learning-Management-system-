"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import {
  listInstructorCourses,
  createInstructorAssignment,
  InstructorCourse,
  InstructorAssignmentCreateData,
  InstructorAssignmentQuestionCreateData,
} from "@/lib/api";
import { generateAssignmentWithAI, AIGenerateAssignmentRequest } from "@/lib/api/ai";

const QUESTION_TYPES = [
  { value: "essay", label: "Essay / Long Answer" },
  { value: "short_answer", label: "Short Answer" },
  { value: "multiple_choice", label: "Multiple Choice" },
  { value: "true_false", label: "True/False" },
  { value: "file_upload", label: "File Upload" },
  { value: "fill_in_blank", label: "Fill in the Blank" },
] as const;

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    draft: "badge-secondary",
    published: "badge-success",
    scheduled: "badge-warning",
    closed: "badge-default",
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function CreateAssignmentPage() {
  const router = useRouter();
  const [courses, setCourses] = useState<InstructorCourse[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const [formData, setFormData] = useState<InstructorAssignmentCreateData>({
    course_id: "",
    title: "",
    description: "",
    instructions: "",
    max_score: 100,
    weight: 10,
    release_date: new Date().toISOString().split("T")[0],
    due_date: new Date(Date.now() + 7 * 24 * 60 * 60 * 1000).toISOString().split("T")[0],
    late_deadline: "",
    grace_period_minutes: 60,
    late_penalty_per_day: 5,
    allowed_file_types: ["pdf", "doc", "docx", "txt", "zip"],
    max_file_size_mb: 10,
    max_submission_attempts: 1,
    allow_resubmission: false,
    resubmission_deadline: "",
    plagiarism_check: true,
    grade_publish_date: "",
    is_group_assignment: false,
    max_group_size: 1,
    auto_open_date: "",
    auto_close_date: "",
    is_scheduled: false,
    questions: [],
  });

  const [editingQuestionIndex, setEditingQuestionIndex] = useState<number | null>(null);
  const [questionFormData, setQuestionFormData] = useState<InstructorAssignmentQuestionCreateData>({
    question_text: "",
    question_type: "essay",
    options: [],
    correct_answer: "",
    points: 10,
    order_index: 0,
  });

  // AI Generation State
  const [aiGenerating, setAIGenerating] = useState(false);
  const [aiGeneratingType, setAIGeneratingType] = useState<'assignment' | 'questions' | null>(null);
  const [aiError, setAIError] = useState<string | null>(null);

  useEffect(() => {
    loadCourses();
  }, []);

  const loadCourses = async () => {
    try {
      const res = await listInstructorCourses(1, 50);
      setCourses(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load courses");
    } finally {
      setLoading(false);
    }
  };

  const handleChange = (field: keyof InstructorAssignmentCreateData, value: string | number | boolean | string[]) => {
    setFormData({ ...formData, [field]: value });
  };

  const handleQuestionChange = (field: keyof InstructorAssignmentQuestionCreateData, value: string | number | string[]) => {
    setQuestionFormData({ ...questionFormData, [field]: value });
  };

  const handleOptionChange = (index: number, value: string) => {
    const newOptions = [...questionFormData.options];
    newOptions[index] = value;
    setQuestionFormData({ ...questionFormData, options: newOptions });
  };

  const addOption = () => {
    setQuestionFormData({ ...questionFormData, options: [...questionFormData.options, ""] });
  };

  const removeOption = (index: number) => {
    const newOptions = questionFormData.options.filter((_, i) => i !== index);
    setQuestionFormData({ ...questionFormData, options: newOptions });
  };

  const startEditQuestion = (index: number) => {
    const q = formData.questions[index];
    setEditingQuestionIndex(index);
    setQuestionFormData({
      question_text: q.question_text,
      question_type: q.question_type,
      options: q.options || [],
      correct_answer: q.correct_answer || "",
      points: q.points,
      order_index: q.order_index,
    });
  };

  const addQuestion = () => {
    if (!questionFormData.question_text.trim()) {
      setError("Question text is required");
      return;
    }
    if (questionFormData.question_type === "multiple_choice" && questionFormData.options.filter(o => o.trim()).length < 2) {
      setError("Multiple choice questions require at least 2 options");
      return;
    }

    const newQuestion: InstructorAssignmentQuestionCreateData = {
      ...questionFormData,
      order_index: formData.questions.length,
    };

    setFormData({ ...formData, questions: [...formData.questions, newQuestion] });
    setQuestionFormData({
      question_text: "",
      question_type: "essay",
      options: [],
      correct_answer: "",
      points: 10,
      order_index: formData.questions.length,
    });
  };

  const saveQuestion = () => {
    if (!questionFormData.question_text.trim()) {
      setError("Question text is required");
      return;
    }

    const updatedQuestions = [...formData.questions];
    updatedQuestions[editingQuestionIndex!] = { ...questionFormData };
    setFormData({ ...formData, questions: updatedQuestions });
    setEditingQuestionIndex(null);
    setQuestionFormData({
      question_text: "",
      question_type: "essay",
      options: [],
      correct_answer: "",
      points: 10,
      order_index: formData.questions.length,
    });
  };

  const cancelEditQuestion = () => {
    setEditingQuestionIndex(null);
    setQuestionFormData({
      question_text: "",
      question_type: "essay",
      options: [],
      correct_answer: "",
      points: 10,
      order_index: formData.questions.length,
    });
  };

  // AI Generation Functions
  const handleGenerateAssignment = async () => {
    if (!formData.course_id) {
      setAIError("Please select a course first");
      return;
    }
    if (!formData.title.trim()) {
      setAIError("Please enter an assignment title first");
      return;
    }
    if (!formData.description.trim()) {
      setAIError("Please enter a description first");
      return;
    }

    setAIGenerating(true);
    setAIGeneratingType('assignment');
    setAIError(null);

    try {
      const aiRequest: AIGenerateAssignmentRequest = {
        course_id: formData.course_id,
        title: formData.title,
        description: formData.description,
        instructions: formData.instructions,
        max_score: formData.max_score,
        weight: formData.weight,
        release_date: formData.release_date,
        due_date: formData.due_date,
        late_deadline: formData.late_deadline || undefined,
        grace_period_minutes: formData.grace_period_minutes,
        late_penalty_per_day: formData.late_penalty_per_day,
        allowed_file_types: formData.allowed_file_types,
        max_file_size_mb: formData.max_file_size_mb,
        max_submission_attempts: formData.max_submission_attempts,
        allow_resubmission: formData.allow_resubmission,
        resubmission_deadline: formData.resubmission_deadline || undefined,
        plagiarism_check: formData.plagiarism_check,
        grade_publish_date: formData.grade_publish_date || undefined,
        is_group_assignment: formData.is_group_assignment,
        max_group_size: formData.max_group_size,
        auto_open_date: formData.auto_open_date || undefined,
        auto_close_date: formData.auto_close_date || undefined,
        is_scheduled: formData.is_scheduled,
        questions: formData.questions,
      };

      const res = await generateAssignmentWithAI(aiRequest);
      
      // Update form with AI-generated content
      if (res.data && res.data.questions) {
        setFormData(prev => ({
          ...prev,
          questions: res.data.questions.map((q: any, index: number) => ({
            question_text: q.question_text,
            question_type: q.question_type,
            options: q.options,
            correct_answer: q.correct_answer,
            points: q.points,
            order_index: index,
          })),
        });
      }

      if (res.data && res.data.description) {
        setFormData(prev => ({
          ...prev,
          description: res.data.description,
        }));
      }

      if (res.data && res.data.instructions) {
        setFormData(prev => ({
          ...prev,
          instructions: res.data.instructions,
        }));
      }

      setSuccess("AI generated assignment content successfully!");
    } catch (err: any) {
      setAIError(err.message || "Failed to generate assignment with AI");
    } finally {
      setAIGenerating(false);
      setAIGeneratingType(null);
    }
  };

  const handleGenerateQuestions = async () => {
    if (!formData.course_id) {
      setAIError("Please select a course first");
      return;
    }
    if (!formData.title.trim()) {
      setAIError("Please enter an assignment title first");
      return;
    }
    if (!formData.description.trim()) {
      setAIError("Please enter a description first");
      return;
    }

    setAIGenerating(true);
    setAIGeneratingType('questions');
    setAIError(null);

    try {
      // This would call the questions generation API
      // For now, show a placeholder
      setSuccess("Question generation would be called here (Gemini only)");
    } catch (err: any) {
      setAIError(err.message || "Failed to generate questions with AI");
    } finally {
      setAIGenerating(false);
      setAIGeneratingType(null);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSuccess(null);

    if (!formData.course_id) {
      setError("Please select a course");
      return;
    }
    if (!formData.title.trim()) {
      setError("Assignment title is required");
      return;
    }
    if (!formData.description.trim()) {
      setError("Assignment description is required");
      return;
    }
    if (new Date(formData.due_date) <= new Date(formData.release_date)) {
      setError("Due date must be after release date");
      return;
    }
    if (formData.auto_open_date && formData.auto_close_date && new Date(formData.auto_open_date) >= new Date(formData.auto_close_date)) {
      setError("Auto-open date must be before auto-close date");
      return;
    }
    if (formData.is_scheduled && !formData.auto_open_date) {
      setError("Auto-open date is required when scheduling is enabled");
      return;
    }
    if (formData.max_score <= 0) {
      setError("Max score must be greater than 0");
      return;
    }

    setSaving(true);
    try {
      const res = await createInstructorAssignment(formData);
      setSuccess("Assignment created successfully!");
      setTimeout(() => {
        router.push(`/instructor/assignments/${res.data.id}`);
      }, 1500);
    } catch (err: any) {
      setError(err.message || "Failed to create assignment");
    } finally {
      setSaving(false);
    }
  };

  const isMCQ = questionFormData.question_type === "multiple_choice";
  const isTF = questionFormData.question_type === "true_false";

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Create Assignment</h1>
        </div>
        <div className="loading">Loading courses...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Create New Assignment</h1>
          <p>Create a new assignment with questions and scheduling options</p>
        </div>
        <div className="header-actions">
          <div className="ai-actions" style={{ display: 'flex', gap: '8px', marginRight: '16px' }}>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={handleGenerateAssignment}
              disabled={aiGenerating || !formData.course_id || !formData.title.trim() || !formData.description.trim()}
            >
              {aiGenerating && aiGeneratingType === 'assignment' ? (
                <>
                  <span className="spinner" style={{ marginRight: '8px' }}></span>
                  Generating...
                </>
              ) : (
                '✨ Generate with AI (Claude)'
              )}
            </button>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={handleGenerateQuestions}
              disabled={aiGenerating || !formData.course_id || !formData.title.trim() || !formData.description.trim()}
            >
              {aiGenerating && aiGeneratingType === 'questions' ? (
                <>
                  <span className="spinner" style={{ marginRight: '8px' }}></span>
                  Generating...
                </>
              ) : (
                '🤖 Generate Questions (Gemini)'
              )}
            </button>
          </div>
          <Link href="/instructor/assignments" className="btn btn-secondary">
            ← Back to Assignments
          </Link>
        </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}
      {aiError && <div className="alert alert-error">AI Error: {aiError}</div>}

      <form onSubmit={handleSubmit} className="assignment-form">
        <section className="form-section">
          <h2>Basic Information</h2>
          <div className="form-grid">
            <div className="form-group">
              <label>Course</label>
              <select
                name="course_id"
                value={formData.course_id}
                onChange={(e) => handleChange("course_id", e.target.value)}
                required
              >
                <option value="">Select a course...</option>
                {courses.map((course) => (
                  <option key={course.id} value={course.id}>
                    {course.title} ({course.code})
                  </option>
                ))}
              </select>
            </div>

            <div className="form-group">
              <label>Title</label>
              <input
                type="text"
                name="title"
                value={formData.title}
                onChange={(e) => handleChange("title", e.target.value)}
                placeholder="e.g., Midterm Exam, Research Paper, Weekly Homework"
                required
              />
            </div>

            <div className="form-group full-width">
              <label>Description</label>
              <textarea
                name="description"
                value={formData.description}
                onChange={(e) => handleChange("description", e.target.value)}
                rows={3}
                placeholder="Brief description of the assignment"
                required
              />
            </div>

            <div className="form-group full-width">
              <label>Instructions (optional)</label>
              <textarea
                name="instructions"
                value={formData.instructions}
                onChange={(e) => handleChange("instructions", e.target.value)}
                rows={4}
                placeholder="Detailed instructions for students..."
              />
            </div>
          </div>
        </section>

        <section className="form-section">
          <h2>Scoring & Weight</h2>
          <div className="form-grid">
            <div className="form-group">
              <label>Max Score</label>
              <input
                type="number"
                name="max_score"
                value={formData.max_score}
                onChange={(e) => handleChange("max_score", parseInt(e.target.value) || 0)}
                min="1"
                required
              />
            </div>

            <div className="form-group">
              <label>Weight (%)</label>
              <input
                type="number"
                name="weight"
                value={formData.weight}
                onChange={(e) => handleChange("weight", parseInt(e.target.value) || 0)}
                min="0"
                max="100"
                required
              />
            </div>

            <div className="form-group">
              <label>Allowed File Types</label>
              <input
                type="text"
                name="allowed_file_types"
                value={formData.allowed_file_types.join(", ")}
                onChange={(e) => handleChange("allowed_file_types", e.target.value.split(",").map(s => s.trim()).filter(Boolean))}
                placeholder="pdf, doc, docx, txt, zip"
              />
            </div>

            <div className="form-group">
              <label>Max File Size (MB)</label>
              <input
                type="number"
                name="max_file_size_mb"
                value={formData.max_file_size_mb}
                onChange={(e) => handleChange("max_file_size_mb", parseInt(e.target.value) || 0)}
                min="1"
              />
            </div>
          </div>
        </section>

        <section className="form-section">
          <h2>Dates & Scheduling</h2>
          <div className="form-grid">
            <div className="form-group">
              <label>Release Date</label>
              <input
                type="datetime-local"
                name="release_date"
                value={formData.release_date}
                onChange={(e) => handleChange("release_date", e.target.value)}
                required
              />
            </div>

            <div className="form-group">
              <label>Due Date</label>
              <input
                type="datetime-local"
                name="due_date"
                value={formData.due_date}
                onChange={(e) => handleChange("due_date", e.target.value)}
                required
              />
            </div>

            <div className="form-group">
              <label>Late Deadline (optional)</label>
              <input
                type="datetime-local"
                name="late_deadline"
                value={formData.late_deadline}
                onChange={(e) => handleChange("late_deadline", e.target.value)}
              />
            </div>

            <div className="form-group">
              <label>Grace Period (minutes)</label>
              <input
                type="number"
                name="grace_period_minutes"
                value={formData.grace_period_minutes}
                onChange={(e) => handleChange("grace_period_minutes", parseInt(e.target.value) || 0)}
                min="0"
              />
            </div>

            <div className="form-group">
              <label>Late Penalty (% per day)</label>
              <input
                type="number"
                name="late_penalty_per_day"
                value={formData.late_penalty_per_day}
                onChange={(e) => handleChange("late_penalty_per_day", parseFloat(e.target.value) || 0)}
                min="0"
                step="0.1"
              />
            </div>

            <div className="form-group">
              <label>
                <input
                  type="checkbox"
                  name="is_scheduled"
                  checked={formData.is_scheduled}
                  onChange={(e) => handleChange("is_scheduled", e.target.checked)}
                />
                Enable Scheduling (Auto-open/close)
              </label>
            </div>

            {formData.is_scheduled && (
              <>
                <div className="form-group">
                  <label>Auto-Open Date</label>
                  <input
                    type="datetime-local"
                    name="auto_open_date"
                    value={formData.auto_open_date}
                    onChange={(e) => handleChange("auto_open_date", e.target.value)}
                  />
                </div>

                <div className="form-group">
                  <label>Auto-Close Date</label>
                  <input
                    type="datetime-local"
                    name="auto_close_date"
                    value={formData.auto_close_date}
                    onChange={(e) => handleChange("auto_close_date", e.target.value)}
                  />
                </div>
              </>
            }

            <div className="form-group">
              <label>Grade Publish Date (optional)</label>
              <input
                type="datetime-local"
                name="grade_publish_date"
                value={formData.grade_publish_date}
                onChange={(e) => handleChange("grade_publish_date", e.target.value)}
              />
            </div>
          </div>
        </section>

        <section className="form-section">
          <h2>Submission Settings</h2>
          <div className="form-grid">
            <div className="form-group">
              <label>Max Submission Attempts</label>
              <input
                type="number"
                name="max_submission_attempts"
                value={formData.max_submission_attempts}
                onChange={(e) => handleChange("max_submission_attempts", parseInt(e.target.value) || 1)}
                min="1"
              />
            </div>

            <div className="form-group">
              <label>
                <input
                  type="checkbox"
                  name="allow_resubmission"
                  checked={formData.allow_resubmission}
                  onChange={(e) => handleChange("allow_resubmission", e.target.checked)}
                />
                Allow Resubmission
              </label>
            </div>

            {formData.allow_resubmission && (
              <div className="form-group">
                <label>Resubmission Deadline (optional)</label>
                <input
                  type="datetime-local"
                  name="resubmission_deadline"
                  value={formData.resubmission_deadline}
                  onChange={(e) => handleChange("resubmission_deadline", e.target.value)}
                />
              </div>
            )}

            <div className="form-group">
              <label>
                <input
                  type="checkbox"
                  name="plagiarism_check"
                  checked={formData.plagiarism_check}
                  onChange={(e) => handleChange("plagiarism_check", e.target.checked)}
                />
                Enable Plagiarism Check
              </label>
            </div>

            <div className="form-group">
              <label>
                <input
                  type="checkbox"
                  name="is_group_assignment"
                  checked={formData.is_group_assignment}
                  onChange={(e) => handleChange("is_group_assignment", e.target.checked)}
                />
                Group Assignment
              </label>
            </div>

            {formData.is_group_assignment && (
              <div className="form-group">
                <label>Max Group Size</label>
                <input
                  type="number"
                  name="max_group_size"
                  value={formData.max_group_size}
                  onChange={(e) => handleChange("max_group_size", parseInt(e.target.value) || 1)}
                  min="2"
                />
              </div>
            )}
          </div>
        </section>

        <section className="form-section">
          <h2>Questions</h2>
          <p className="section-description">Add questions to this assignment. Questions will be presented to students in order.</p>

          {formData.questions.length === 0 ? (
            <div className="empty-state">
              <p>No questions added yet. Add your first question below.</p>
            </div>
          ) : (
            <div className="questions-list">
              {formData.questions.map((question, index) => (
                <div key={index} className="question-item">
                  <div className="question-header">
                    <span className="question-number">Q{index + 1}</span>
                    <span className="question-type-badge">{question.question_type.replace("_", " ")}</span>
                    <span className="question-points">{question.points} pts</span>
                    <div className="question-actions">
                      <button
                        type="button"
                        className="btn btn-sm btn-secondary"
                        onClick={() => startEditQuestion(index)}
                      >
                        Edit
                      </button>
                      <button
                        type="button"
                        className="btn btn-sm btn-danger"
                        onClick={() => removeQuestion(index)}
                      >
                        Delete
                      </button>
                      {index > 0 && (
                        <button
                          type="button"
                          className="btn btn-sm btn-secondary"
                          onClick={() => moveQuestion(index, index - 1)}
                        >
                          ↑
                        </button>
                      )}
                      {index < formData.questions.length - 1 && (
                        <button
                          type="button"
                          className="btn btn-sm btn-secondary"
                          onClick={() => moveQuestion(index, index + 1)}
                        >
                          ↓
                        </button>
                      )}
                    </div>
                  </div>
                  <div className="question-preview">
                    <p><strong>Q:</strong> {question.question_text}</p>
                    {question.question_type === "multiple_choice" && question.options && (
                      <ul>
                        {question.options.map((opt, i) => (
                          <li key={i}>
                            {opt} {question.correct_answer === i.toString() && <span className="correct-marker"> ✓</span>}
                          </li>
                        ))}
                      </ul>
                    )}
                    {question.correct_answer && question.question_type !== "multiple_choice" && (
                      <p><strong>Answer:</strong> {question.correct_answer}</p>
                    )}
                    <p className="question-meta">Points: {question.points} | Type: {question.question_type.replace("_", " ")}</p>
                  </div>
                </div>
              ))}
            </div>
          )}

          <div className="question-form-section">
            <h3>{editingQuestionIndex !== null ? "Edit Question" : "Add New Question"}</h3>
            <form onSubmit={(e) => { e.preventDefault(); editingQuestionIndex !== null ? saveQuestion() : addQuestion(); }} className="question-form">
              <div className="form-grid">
                <div className="form-group full-width">
                  <label>Question Text</label>
                  <textarea
                    value={questionFormData.question_text}
                    onChange={(e) => handleQuestionChange("question_text", e.target.value)}
                    rows={3}
                    placeholder="Enter your question..."
                    required
                  />
                </div>

                <div className="form-group">
                  <label>Question Type</label>
                  <select
                    value={questionFormData.question_type}
                    onChange={(e) => handleQuestionChange("question_type", e.target.value)}
                  >
                    {QUESTION_TYPES.map((type) => (
                      <option key={type.value} value={type.value}>{type.label}</option>
                    ))}
                  </select>
                </div>

                <div className="form-group">
                  <label>Points</label>
                  <input
                    type="number"
                    value={questionFormData.points}
                    onChange={(e) => handleQuestionChange("points", parseInt(e.target.value) || 0)}
                    min="1"
                    max="100"
                  />
                </div>

                {isMCQ && (
                  <div className="form-group full-width">
                    <label>Options (at least 2 required)</label>
                    {questionFormData.options.map((option, index) => (
                      <div key={index} className="option-row">
                        <input
                          type="text"
                          value={option}
                          onChange={(e) => handleOptionChange(index, e.target.value)}
                          placeholder={`Option ${index + 1}`}
                        />
                        <button
                          type="button"
                          className="btn btn-sm btn-danger"
                          onClick={() => removeOption(index)}
                        >
                          ×
                        </button>
                      </div>
                    ))}
                    <button
                      type="button"
                      className="btn btn-sm btn-secondary"
                      onClick={addOption}
                    >
                      + Add Option
                    </button>
                    <p className="hint">Mark the correct answer by entering the option number (0-based) in the Correct Answer field below.</p>
                  </div>
                )}

                {!isMCQ && !isTF && (
                  <div className="form-group">
                    <label>Correct Answer (optional)</label>
                    <input
                      type="text"
                      value={questionFormData.correct_answer}
                      onChange={(e) => handleQuestionChange("correct_answer", e.target.value)}
                      placeholder="Enter the expected answer for auto-grading"
                    />
                  </div>
                )}

                {isTF && (
                  <div className="form-group">
                    <label>Correct Answer</label>
                    <select
                      value={questionFormData.correct_answer}
                      onChange={(e) => handleQuestionChange("correct_answer", e.target.value)}
                    >
                      <option value="true">True</option>
                      <option value="false">False</option>
                    </select>
                  </div>
                )}

                <div className="form-group">
                  <label>Order Index</label>
                  <input
                    type="number"
                    value={questionFormData.order_index}
                    onChange={(e) => handleQuestionChange("order_index", parseInt(e.target.value) || 0)}
                    min="0"
                  />
                </div>
              </div>
              <div className="form-actions">
                <button
                  type="button"
                  className="btn btn-secondary"
                  onClick={editingQuestionIndex !== null ? cancelEditQuestion : () => {}}
                >
                  {editingQuestionIndex !== null ? "Cancel" : "Clear"}
                </button>
                <button
                  type="submit"
                  className="btn btn-primary"
                >
                  {editingQuestionIndex !== null ? "Save Question" : "Add Question"}
                </button>
              </div>
            </form>
          </div>
        </section>

        <div className="form-actions">
          <button type="submit" className="btn btn-primary btn-large" disabled={saving}>
            {saving ? "Creating..." : "Create Assignment"}
          </button>
          <Link href="/instructor/assignments" className="btn btn-secondary btn-large">
            Cancel
          </Link>
        </div>
      </form>
    </div>
  );
}