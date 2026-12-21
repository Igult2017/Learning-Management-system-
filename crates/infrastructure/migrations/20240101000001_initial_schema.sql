-- College LMS Initial Database Schema
-- Migration: 20240101000001_initial_schema

-- Enable required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "citext";

-- Custom types
CREATE TYPE user_role AS ENUM (
    'system_admin',
    'college_principal',
    'registrar',
    'head_of_department',
    'lecturer',
    'student',
    'finance_officer'
);

CREATE TYPE user_status AS ENUM (
    'active',
    'inactive',
    'suspended',
    'pending_verification'
);

CREATE TYPE academic_year_status AS ENUM (
    'current',
    'upcoming',
    'completed'
);

CREATE TYPE semester_type AS ENUM (
    'semester_1',
    'semester_2',
    'summer',
    'trimester_1',
    'trimester_2',
    'trimester_3'
);

CREATE TYPE enrollment_status AS ENUM (
    'pending',
    'active',
    'dropped',
    'completed',
    'withdrawn',
    'suspended'
);

CREATE TYPE course_status AS ENUM (
    'draft',
    'published',
    'archived'
);

CREATE TYPE assignment_status AS ENUM (
    'draft',
    'published',
    'closed'
);

CREATE TYPE submission_status AS ENUM (
    'draft',
    'submitted',
    'late',
    'graded',
    'returned'
);

CREATE TYPE examination_status AS ENUM (
    'draft',
    'scheduled',
    'active',
    'completed',
    'cancelled'
);

CREATE TYPE attempt_status AS ENUM (
    'in_progress',
    'submitted',
    'auto_submitted',
    'graded',
    'abandoned'
);

CREATE TYPE quiz_status AS ENUM (
    'draft',
    'published',
    'closed'
);

CREATE TYPE question_type AS ENUM (
    'multiple_choice',
    'true_false',
    'short_answer',
    'essay',
    'matching',
    'fill_blank'
);

CREATE TYPE attendance_status AS ENUM (
    'present',
    'absent',
    'late',
    'excused'
);

CREATE TYPE fee_type AS ENUM (
    'tuition',
    'registration',
    'examination',
    'library',
    'laboratory',
    'hostel',
    'transport',
    'other'
);

CREATE TYPE payment_status AS ENUM (
    'pending',
    'completed',
    'failed',
    'refunded',
    'cancelled'
);

CREATE TYPE notification_type AS ENUM (
    'info',
    'warning',
    'success',
    'error',
    'deadline_reminder',
    'grade_published',
    'assignment_due',
    'examination_reminder'
);

CREATE TYPE file_type AS ENUM (
    'profile_image',
    'course_material',
    'lesson_content',
    'video_resource',
    'assignment_submission',
    'examination_attachment',
    'receipt',
    'academic_document',
    'other'
);

CREATE TYPE deadline_extension_status AS ENUM (
    'pending',
    'approved',
    'rejected',
    'expired'
);

CREATE TYPE result_approval_status AS ENUM (
    'pending',
    'approved',
    'rejected',
    'requires_revision'
);

CREATE TYPE deadline_type AS ENUM (
    'assignment',
    'examination',
    'quiz',
    'registration',
    'payment',
    'document_submission',
    'other'
);

CREATE TYPE assignment_role AS ENUM (
    'primary',
    'co_lecturer',
    'teaching_assistant',
    'guest_lecturer'
);

CREATE TYPE course_type AS ENUM (
    'core',
    'elective',
    'foundation',
    'specialization',
    'research',
    'internship',
    'thesis'
);

CREATE TYPE course_level AS ENUM (
    'level_100',
    'level_200',
    'level_300',
    'level_400',
    'level_500',
    'level_600',
    'level_700'
);

CREATE TYPE degree_type AS ENUM (
    'certificate',
    'diploma',
    'bachelor',
    'postgraduate_diploma',
    'master',
    'phd'
);

CREATE TYPE academic_title AS ENUM (
    'professor',
    'associate_professor',
    'senior_lecturer',
    'lecturer',
    'assistant_lecturer',
    'teaching_assistant',
    'graduate_assistant'
);

CREATE TYPE employment_status AS ENUM (
    'full_time',
    'part_time',
    'contract',
    'adjunct',
    'visiting',
    'on_leave',
    'retired'
);

CREATE TYPE student_status AS ENUM (
    'active',
    'on_leave',
    'graduated',
    'withdrawn',
    'suspended',
    'expelled'
);

CREATE TYPE gender AS ENUM (
    'male',
    'female',
    'other'
);

CREATE TYPE week_day AS ENUM (
    'monday',
    'tuesday',
    'wednesday',
    'thursday',
    'friday',
    'saturday',
    'sunday'
);

CREATE TYPE material_type AS ENUM (
    'document',
    'video',
    'audio',
    'presentation',
    'spreadsheet',
    'image',
    'link',
    'archive',
    'other'
);

CREATE TYPE payment_method AS ENUM (
    'cash',
    'bank_transfer',
    'mobile_money',
    'card',
    'cheque',
    'other'
);

CREATE TYPE account_status AS ENUM (
    'current',
    'overdue',
    'delinquent',
    'suspended',
    'clear'
);

CREATE TYPE calendar_event_type AS ENUM (
    'assignment_due',
    'examination',
    'quiz',
    'class',
    'holiday',
    'registration',
    'payment_due',
    'meeting',
    'other'
);

CREATE TYPE difficulty AS ENUM (
    'easy',
    'medium',
    'hard'
);

CREATE TYPE export_format AS ENUM (
    'csv',
    'excel',
    'pdf',
    'json'
);

CREATE TYPE attendance_status_summary AS ENUM (
    'excellent',
    'good',
    'satisfactory',
    'below_threshold',
    'critical'
);

CREATE TYPE financial_export_type AS ENUM (
    'invoices',
    'payments',
    'outstanding_balances',
    'revenue_by_program',
    'revenue_by_fee_type',
    'student_balances'
);

-- Users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email CITEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    first_name VARCHAR(100) NOT NULL,
    last_name VARCHAR(100) NOT NULL,
    phone VARCHAR(20),
    profile_image TEXT,
    role user_role NOT NULL DEFAULT 'student',
    status user_status NOT NULL DEFAULT 'pending_verification',
    email_verified BOOLEAN NOT NULL DEFAULT FALSE,
    last_login TIMESTAMPTZ,
    failed_login_attempts INTEGER NOT NULL DEFAULT 0,
    locked_until TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_role ON users(role);
CREATE INDEX idx_users_status ON users(status);

-- Students table
CREATE TABLE students (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    registration_number VARCHAR(20) NOT NULL UNIQUE,
    date_of_birth DATE NOT NULL,
    gender gender NOT NULL,
    nationality VARCHAR(100) NOT NULL,
    address TEXT,
    emergency_contact_name VARCHAR(200),
    emergency_contact_relationship VARCHAR(50),
    emergency_contact_phone VARCHAR(20),
    emergency_contact_email CITEXT,
    admission_date DATE NOT NULL,
    current_status student_status NOT NULL DEFAULT 'active',
    program_id UUID REFERENCES programs(id) ON DELETE SET NULL,
    department_id UUID REFERENCES departments(id) ON DELETE SET NULL,
    academic_advisor_id UUID REFERENCES lecturers(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_students_user_id ON students(user_id);
CREATE INDEX idx_students_registration ON students(registration_number);
CREATE INDEX idx_students_program ON students(program_id);
CREATE INDEX idx_students_department ON students(department_id);

-- Lecturers table
CREATE TABLE lecturers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    employee_number VARCHAR(20) NOT NULL UNIQUE,
    title academic_title NOT NULL,
    specialization TEXT[] NOT NULL DEFAULT '{}',
    qualification TEXT NOT NULL,
    department_id UUID NOT NULL REFERENCES departments(id) ON DELETE RESTRICT,
    hire_date DATE NOT NULL,
    employment_status employment_status NOT NULL DEFAULT 'full_time',
    office_location VARCHAR(200),
    office_hours JSONB NOT NULL DEFAULT '[]',
    max_course_load SMALLINT NOT NULL DEFAULT 6,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_lecturers_user_id ON lecturers(user_id);
CREATE INDEX idx_lecturers_employee ON lecturers(employee_number);
CREATE INDEX idx_lecturers_department ON lecturers(department_id);

-- Faculties table
CREATE TABLE faculties (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(200) NOT NULL,
    code VARCHAR(10) NOT NULL UNIQUE,
    description TEXT,
    dean_id UUID REFERENCES lecturers(id) ON DELETE SET NULL,
    established_date DATE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_faculties_code ON faculties(code);

-- Departments table
CREATE TABLE departments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    faculty_id UUID NOT NULL REFERENCES faculties(id) ON DELETE RESTRICT,
    name VARCHAR(200) NOT NULL,
    code VARCHAR(10) NOT NULL UNIQUE,
    description TEXT,
    head_id UUID REFERENCES lecturers(id) ON DELETE SET NULL,
    established_date DATE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_departments_faculty ON departments(faculty_id);
CREATE INDEX idx_departments_code ON departments(code);

-- Programs table
CREATE TABLE programs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    department_id UUID NOT NULL REFERENCES departments(id) ON DELETE RESTRICT,
    name VARCHAR(200) NOT NULL,
    code VARCHAR(20) NOT NULL UNIQUE,
    description TEXT,
    degree_type VARCHAR(50) NOT NULL,
    duration_years SMALLINT NOT NULL,
    total_credits SMALLINT NOT NULL,
    admission_requirements TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_programs_department ON programs(department_id);
CREATE INDEX idx_programs_code ON programs(code);

-- Academic Years table
CREATE TABLE academic_years (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(50) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'upcoming',
    registration_start DATE NOT NULL,
    registration_end DATE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_academic_years_status ON academic_years(status);

-- Semesters table
CREATE TABLE semesters (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE CASCADE,
    semester_type VARCHAR(20) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    registration_start DATE NOT NULL,
    registration_end DATE NOT NULL,
    exam_start DATE NOT NULL,
    exam_end DATE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_semesters_academic_year ON semesters(academic_year_id);
CREATE UNIQUE INDEX idx_semesters_year_type ON semesters(academic_year_id, semester_type);

-- Courses table
CREATE TABLE courses (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    program_id UUID NOT NULL REFERENCES programs(id) ON DELETE RESTRICT,
    code VARCHAR(15) NOT NULL,
    name VARCHAR(200) NOT NULL,
    description TEXT,
    credits SMALLINT NOT NULL CHECK (credits > 0 AND credits <= 12),
    course_type VARCHAR(20) NOT NULL DEFAULT 'core',
    level VARCHAR(20) NOT NULL,
    prerequisites UUID[] NOT NULL DEFAULT '{}',
    objectives TEXT[] NOT NULL DEFAULT '{}',
    learning_outcomes TEXT[] NOT NULL DEFAULT '{}',
    syllabus TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_courses_program ON courses(program_id);
CREATE INDEX idx_courses_code ON courses(code);
CREATE INDEX idx_courses_status ON courses(status);

-- Course Prerequisites
CREATE TABLE course_prerequisites (
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    prerequisite_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    is_mandatory BOOLEAN NOT NULL DEFAULT TRUE,
    minimum_grade VARCHAR(5),
    PRIMARY KEY (course_id, prerequisite_id)
);

-- Course Enrollments
CREATE TABLE course_enrollments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    semester_id UUID NOT NULL REFERENCES semesters(id) ON DELETE CASCADE,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    enrolled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    dropped_at TIMESTAMPTZ,
    final_grade VARCHAR(5),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_enrollments_student ON course_enrollments(student_id);
CREATE INDEX idx_enrollments_course ON course_enrollments(course_id);
CREATE INDEX idx_enrollments_semester ON course_enrollments(semester_id);
CREATE INDEX idx_enrollments_status ON course_enrollments(status);
CREATE UNIQUE INDEX idx_enrollments_unique ON course_enrollments(student_id, course_id, semester_id);

-- Lecturer Course Assignments
CREATE TABLE lecturer_course_assignments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    lecturer_id UUID NOT NULL REFERENCES lecturers(id) ON DELETE CASCADE,
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    semester_id UUID NOT NULL REFERENCES semesters(id) ON DELETE CASCADE,
    role VARCHAR(30) NOT NULL DEFAULT 'primary',
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_lca_lecturer ON lecturer_course_assignments(lecturer_id);
CREATE INDEX idx_lca_course ON lecturer_course_assignments(course_id);
CREATE INDEX idx_lca_semester ON lecturer_course_assignments(semester_id);
CREATE UNIQUE INDEX idx_lca_unique ON lecturer_course_assignments(lecturer_id, course_id, semester_id);

-- Course Modules
CREATE TABLE course_modules (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    order_index SMALLINT NOT NULL DEFAULT 0,
    release_date TIMESTAMPTZ,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_modules_course ON course_modules(course_id);

-- Lessons
CREATE TABLE lessons (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    module_id UUID NOT NULL REFERENCES course_modules(id) ON DELETE CASCADE,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    content TEXT,
    order_index SMALLINT NOT NULL DEFAULT 0,
    duration_minutes SMALLINT,
    release_date TIMESTAMPTZ,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    requires_completion BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_lessons_module ON lessons(module_id);

-- Learning Materials
CREATE TABLE learning_materials (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    lesson_id UUID REFERENCES lessons(id) ON DELETE CASCADE,
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    material_type VARCHAR(30) NOT NULL,
    file_url TEXT,
    external_url TEXT,
    file_size BIGINT,
    mime_type VARCHAR(100),
    is_downloadable BOOLEAN NOT NULL DEFAULT TRUE,
    order_index SMALLINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_materials_lesson ON learning_materials(lesson_id);
CREATE INDEX idx_materials_course ON learning_materials(course_id);

-- Lesson Progress
CREATE TABLE lesson_progress (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    lesson_id UUID NOT NULL REFERENCES lessons(id) ON DELETE CASCADE,
    is_completed BOOLEAN NOT NULL DEFAULT FALSE,
    completed_at TIMESTAMPTZ,
    time_spent_minutes INTEGER NOT NULL DEFAULT 0,
    last_position TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_progress_student ON lesson_progress(student_id);
CREATE INDEX idx_progress_lesson ON lesson_progress(lesson_id);
CREATE UNIQUE INDEX idx_progress_unique ON lesson_progress(student_id, lesson_id);

-- Course Announcements
CREATE TABLE course_announcements (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title VARCHAR(200) NOT NULL,
    content TEXT NOT NULL,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_announcements_course ON course_announcements(course_id);

-- Assignments
CREATE TABLE assignments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    lecturer_id UUID NOT NULL REFERENCES lecturers(id) ON DELETE RESTRICT,
    title VARCHAR(200) NOT NULL,
    description TEXT NOT NULL,
    instructions TEXT,
    max_score SMALLINT NOT NULL DEFAULT 100,
    weight SMALLINT NOT NULL DEFAULT 100 CHECK (weight >= 0 AND weight <= 100),
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    release_date TIMESTAMPTZ NOT NULL,
    due_date TIMESTAMPTZ NOT NULL,
    late_deadline TIMESTAMPTZ,
    grace_period_minutes INTEGER NOT NULL DEFAULT 0,
    late_penalty_per_day SMALLINT NOT NULL DEFAULT 0 CHECK (late_penalty_per_day >= 0 AND late_penalty_per_day <= 100),
    allowed_file_types TEXT[] NOT NULL DEFAULT '{}',
    max_file_size_mb INTEGER NOT NULL DEFAULT 50,
    max_submission_attempts SMALLINT NOT NULL DEFAULT 1,
    allow_resubmission BOOLEAN NOT NULL DEFAULT FALSE,
    resubmission_deadline TIMESTAMPTZ,
    plagiarism_check BOOLEAN NOT NULL DEFAULT FALSE,
    grade_publish_date TIMESTAMPTZ,
    is_group_assignment BOOLEAN NOT NULL DEFAULT FALSE,
    max_group_size SMALLINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_assignments_course ON assignments(course_id);
CREATE INDEX idx_assignments_lecturer ON assignments(lecturer_id);
CREATE INDEX idx_assignments_status ON assignments(status);
CREATE INDEX idx_assignments_dates ON assignments(release_date, due_date);

-- Assignment Attachments
CREATE TABLE assignment_attachments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    assignment_id UUID NOT NULL REFERENCES assignments(id) ON DELETE CASCADE,
    file_name VARCHAR(255) NOT NULL,
    file_url TEXT NOT NULL,
    file_size BIGINT NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    uploaded_by UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_assignment_attachments_assignment ON assignment_attachments(assignment_id);

-- Assignment Submissions
CREATE TABLE assignment_submissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    assignment_id UUID NOT NULL REFERENCES assignments(id) ON DELETE CASCADE,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    group_id UUID,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    content TEXT,
    submitted_at TIMESTAMPTZ,
    attempt_number SMALLINT NOT NULL DEFAULT 1,
    is_late BOOLEAN NOT NULL DEFAULT FALSE,
    late_minutes INTEGER NOT NULL DEFAULT 0,
    graded_at TIMESTAMPTZ,
    graded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    score SMALLINT,
    feedback TEXT,
    plagiarism_score REAL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_submissions_assignment ON assignment_submissions(assignment_id);
CREATE INDEX idx_submissions_student ON assignment_submissions(student_id);
CREATE INDEX idx_submissions_status ON assignment_submissions(status);
CREATE UNIQUE INDEX idx_submissions_unique ON assignment_submissions(student_id, assignment_id, attempt_number);

-- Submission Files
CREATE TABLE submission_files (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    submission_id UUID NOT NULL REFERENCES assignment_submissions(id) ON DELETE CASCADE,
    file_name VARCHAR(255) NOT NULL,
    file_url TEXT NOT NULL,
    file_size BIGINT NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_submission_files_submission ON submission_files(submission_id);

-- Examinations
CREATE TABLE examinations (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    lecturer_id UUID NOT NULL REFERENCES lecturers(id) ON DELETE RESTRICT,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    instructions TEXT,
    max_score SMALLINT NOT NULL DEFAULT 100,
    weight SMALLINT NOT NULL DEFAULT 100 CHECK (weight >= 0 AND weight <= 100),
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    available_from TIMESTAMPTZ NOT NULL,
    available_until TIMESTAMPTZ NOT NULL,
    duration_minutes SMALLINT NOT NULL,
    max_attempts SMALLINT NOT NULL DEFAULT 1,
    randomize_questions BOOLEAN NOT NULL DEFAULT FALSE,
    randomize_options BOOLEAN NOT NULL DEFAULT FALSE,
    show_results_immediately BOOLEAN NOT NULL DEFAULT FALSE,
    result_publish_date TIMESTAMPTZ,
    pass_mark SMALLINT NOT NULL DEFAULT 50 CHECK (pass_mark >= 0 AND pass_mark <= 100),
    allow_review BOOLEAN NOT NULL DEFAULT TRUE,
    require_lockdown_browser BOOLEAN NOT NULL DEFAULT FALSE,
    additional_time_per_student JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_examinations_course ON examinations(course_id);
CREATE INDEX idx_examinations_lecturer ON examinations(lecturer_id);
CREATE INDEX idx_examinations_status ON examinations(status);
CREATE INDEX idx_examinations_dates ON examinations(available_from, available_until);

-- Examination Questions
CREATE TABLE examination_questions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    examination_id UUID NOT NULL REFERENCES examinations(id) ON DELETE CASCADE,
    question_text TEXT NOT NULL,
    question_type VARCHAR(30) NOT NULL,
    options JSONB NOT NULL DEFAULT '[]',
    correct_answer TEXT,
    points SMALLINT NOT NULL DEFAULT 1,
    order_index SMALLINT NOT NULL DEFAULT 0,
    explanation TEXT,
    tags TEXT[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_exam_questions_examination ON examination_questions(examination_id);

-- Examination Attempts
CREATE TABLE examination_attempts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    examination_id UUID NOT NULL REFERENCES examinations(id) ON DELETE CASCADE,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    status VARCHAR(20) NOT NULL DEFAULT 'in_progress',
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    submitted_at TIMESTAMPTZ,
    time_remaining_seconds INTEGER,
    score SMALLINT,
    is_graded BOOLEAN NOT NULL DEFAULT FALSE,
    graded_at TIMESTAMPTZ,
    graded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    feedback TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_attempts_examination ON examination_attempts(examination_id);
CREATE INDEX idx_attempts_student ON examination_attempts(student_id);
CREATE INDEX idx_attempts_status ON examination_attempts(status);
CREATE UNIQUE INDEX idx_attempts_unique ON examination_attempts(student_id, examination_id, created_at);

-- Student Answers
CREATE TABLE student_answers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    attempt_id UUID NOT NULL REFERENCES examination_attempts(id) ON DELETE CASCADE,
    question_id UUID NOT NULL REFERENCES examination_questions(id) ON DELETE CASCADE,
    answer_text TEXT,
    selected_options UUID[] NOT NULL DEFAULT '{}',
    matched_pairs JSONB NOT NULL DEFAULT '[]',
    is_correct BOOLEAN,
    points_earned SMALLINT,
    graded_at TIMESTAMPTZ,
    graded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_answers_attempt ON student_answers(attempt_id);
CREATE INDEX idx_answers_question ON student_answers(question_id);
CREATE UNIQUE INDEX idx_answers_unique ON student_answers(attempt_id, question_id);

-- Quizzes
CREATE TABLE quizzes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    lecturer_id UUID NOT NULL REFERENCES lecturers(id) ON DELETE RESTRICT,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    instructions TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    opens_at TIMESTAMPTZ NOT NULL,
    closes_at TIMESTAMPTZ NOT NULL,
    time_limit_minutes SMALLINT,
    max_attempts SMALLINT NOT NULL DEFAULT 1,
    randomize_questions BOOLEAN NOT NULL DEFAULT FALSE,
    randomize_options BOOLEAN NOT NULL DEFAULT FALSE,
    show_correct_answers BOOLEAN NOT NULL DEFAULT FALSE,
    show_results_after_attempt BOOLEAN NOT NULL DEFAULT FALSE,
    result_publish_date TIMESTAMPTZ,
    pass_mark SMALLINT NOT NULL DEFAULT 50 CHECK (pass_mark >= 0 AND pass_mark <= 100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_quizzes_course ON quizzes(course_id);
CREATE INDEX idx_quizzes_lecturer ON quizzes(lecturer_id);
CREATE INDEX idx_quizzes_status ON quizzes(status);
CREATE INDEX idx_quizzes_dates ON quizzes(opens_at, closes_at);

-- Quiz Questions
CREATE TABLE quiz_questions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    quiz_id UUID NOT NULL REFERENCES quizzes(id) ON DELETE CASCADE,
    question_text TEXT NOT NULL,
    question_type VARCHAR(30) NOT NULL,
    options JSONB NOT NULL DEFAULT '[]',
    correct_answer TEXT,
    points SMALLINT NOT NULL DEFAULT 1,
    order_index SMALLINT NOT NULL DEFAULT 0,
    explanation TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_quiz_questions_quiz ON quiz_questions(quiz_id);

-- Quiz Attempts
CREATE TABLE quiz_attempts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    quiz_id UUID NOT NULL REFERENCES quizzes(id) ON DELETE CASCADE,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    attempt_number SMALLINT NOT NULL DEFAULT 1,
    status VARCHAR(20) NOT NULL DEFAULT 'in_progress',
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    submitted_at TIMESTAMPTZ,
    score SMALLINT,
    is_graded BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_quiz_attempts_quiz ON quiz_attempts(quiz_id);
CREATE INDEX idx_quiz_attempts_student ON quiz_attempts(student_id);
CREATE UNIQUE INDEX idx_quiz_attempts_unique ON quiz_attempts(student_id, quiz_id, attempt_number);

-- Quiz Answers
CREATE TABLE quiz_answers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    attempt_id UUID NOT NULL REFERENCES quiz_attempts(id) ON DELETE CASCADE,
    question_id UUID NOT NULL REFERENCES quiz_questions(id) ON DELETE CASCADE,
    answer_text TEXT,
    selected_options UUID[] NOT NULL DEFAULT '{}',
    is_correct BOOLEAN,
    points_earned SMALLINT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_quiz_answers_attempt ON quiz_answers(attempt_id);
CREATE UNIQUE INDEX idx_quiz_answers_unique ON quiz_answers(attempt_id, question_id);

-- Question Bank
CREATE TABLE bank_questions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    question_text TEXT NOT NULL,
    question_type VARCHAR(30) NOT NULL,
    options JSONB NOT NULL DEFAULT '[]',
    correct_answer TEXT,
    points SMALLINT NOT NULL DEFAULT 1,
    explanation TEXT,
    tags TEXT[] NOT NULL DEFAULT '{}',
    difficulty VARCHAR(20) NOT NULL DEFAULT 'medium',
    course_ids UUID[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_bank_questions_difficulty ON bank_questions(difficulty);
CREATE INDEX idx_bank_questions_tags ON bank_questions USING GIN(tags);

-- Deadlines
CREATE TABLE deadlines (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    title VARCHAR(200) NOT NULL,
    description TEXT,
    deadline_type VARCHAR(30) NOT NULL,
    course_id UUID REFERENCES courses(id) ON DELETE CASCADE,
    assignment_id UUID REFERENCES assignments(id) ON DELETE CASCADE,
    examination_id UUID REFERENCES examinations(id) ON DELETE CASCADE,
    quiz_id UUID REFERENCES quizzes(id) ON DELETE CASCADE,
    due_date TIMESTAMPTZ NOT NULL,
    reminder_schedule JSONB NOT NULL DEFAULT '[]',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_deadlines_course ON deadlines(course_id);
CREATE INDEX idx_deadlines_type ON deadlines(deadline_type);
CREATE INDEX idx_deadlines_due_date ON deadlines(due_date);

-- Deadline Extensions
CREATE TABLE deadline_extensions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    deadline_id UUID NOT NULL REFERENCES deadlines(id) ON DELETE CASCADE,
    student_id UUID REFERENCES students(id) ON DELETE CASCADE,
    course_id UUID REFERENCES courses(id) ON DELETE CASCADE,
    requested_by UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    approved_by UUID REFERENCES users(id) ON DELETE SET NULL,
    original_due_date TIMESTAMPTZ NOT NULL,
    new_due_date TIMESTAMPTZ NOT NULL,
    reason TEXT NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    approved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_extensions_deadline ON deadline_extensions(deadline_id);
CREATE INDEX idx_extensions_student ON deadline_extensions(student_id);
CREATE INDEX idx_extensions_status ON deadline_extensions(status);

-- Attendance Records
CREATE TABLE attendance_records (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    session_date DATE NOT NULL,
    session_time TIME NOT NULL,
    status VARCHAR(20) NOT NULL,
    recorded_by UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_attendance_course ON attendance_records(course_id);
CREATE INDEX idx_attendance_student ON attendance_records(student_id);
CREATE INDEX idx_attendance_date ON attendance_records(session_date);
CREATE UNIQUE INDEX idx_attendance_unique ON attendance_records(student_id, course_id, session_date);

-- Notifications
CREATE TABLE notifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    notification_type VARCHAR(30) NOT NULL,
    title VARCHAR(200) NOT NULL,
    message TEXT NOT NULL,
    reference_id UUID,
    reference_type VARCHAR(50),
    is_read BOOLEAN NOT NULL DEFAULT FALSE,
    read_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_user ON notifications(user_id);
CREATE INDEX idx_notifications_read ON notifications(is_read);
CREATE INDEX idx_notifications_created ON notifications(created_at);

-- Fee Structures
CREATE TABLE fee_structures (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    program_id UUID NOT NULL REFERENCES programs(id) ON DELETE CASCADE,
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE CASCADE,
    fee_type VARCHAR(30) NOT NULL,
    amount BIGINT NOT NULL CHECK (amount >= 0),
    due_date DATE NOT NULL,
    is_mandatory BOOLEAN NOT NULL DEFAULT TRUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_fees_program_year ON fee_structures(program_id, academic_year_id);

-- Student Accounts
CREATE TABLE student_accounts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    student_id UUID NOT NULL UNIQUE REFERENCES students(id) ON DELETE CASCADE,
    balance BIGINT NOT NULL DEFAULT 0 CHECK (balance >= 0),
    total_charged BIGINT NOT NULL DEFAULT 0,
    total_paid BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Invoices
CREATE TABLE invoices (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    fee_structure_id UUID NOT NULL REFERENCES fee_structures(id) ON DELETE RESTRICT,
    amount BIGINT NOT NULL CHECK (amount >= 0),
    due_date DATE NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    invoice_number VARCHAR(50) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_invoices_student ON invoices(student_id);
CREATE INDEX idx_invoices_status ON invoices(status);
CREATE INDEX idx_invoices_due_date ON invoices(due_date);
CREATE UNIQUE INDEX idx_invoices_number ON invoices(invoice_number);

-- Payments
CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    invoice_id UUID NOT NULL REFERENCES invoices(id) ON DELETE RESTRICT,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    amount BIGINT NOT NULL CHECK (amount > 0),
    payment_method VARCHAR(30) NOT NULL,
    transaction_id VARCHAR(100),
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    paid_at TIMESTAMPTZ,
    receipt_number VARCHAR(50) UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_payments_invoice ON payments(invoice_id);
CREATE INDEX idx_payments_student ON payments(student_id);
CREATE INDEX idx_payments_status ON payments(status);
CREATE INDEX idx_payments_transaction ON payments(transaction_id);

-- Receipts
CREATE TABLE receipts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    payment_id UUID NOT NULL UNIQUE REFERENCES payments(id) ON DELETE CASCADE,
    receipt_number VARCHAR(50) NOT NULL UNIQUE,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Audit Logs
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(100) NOT NULL,
    entity_type VARCHAR(100) NOT NULL,
    entity_id UUID,
    old_values JSONB,
    new_values JSONB,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_user ON audit_logs(user_id);
CREATE INDEX idx_audit_entity ON audit_logs(entity_type, entity_id);
CREATE INDEX idx_audit_created ON audit_logs(created_at);

-- Updated at trigger function
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Apply updated_at triggers
CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_students_updated_at BEFORE UPDATE ON students FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_lecturers_updated_at BEFORE UPDATE ON lecturers FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_faculties_updated_at BEFORE UPDATE ON faculties FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_departments_updated_at BEFORE UPDATE ON departments FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_programs_updated_at BEFORE UPDATE ON programs FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_academic_years_updated_at BEFORE UPDATE ON academic_years FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_semesters_updated_at BEFORE UPDATE ON semesters FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_courses_updated_at BEFORE UPDATE ON courses FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_course_modules_updated_at BEFORE UPDATE ON course_modules FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_lessons_updated_at BEFORE UPDATE ON lessons FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_learning_materials_updated_at BEFORE UPDATE ON learning_materials FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_course_announcements_updated_at BEFORE UPDATE ON course_announcements FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_assignments_updated_at BEFORE UPDATE ON assignments FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_examinations_updated_at BEFORE UPDATE ON examinations FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_examination_questions_updated_at BEFORE UPDATE ON examination_questions FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_quizzes_updated_at BEFORE UPDATE ON quizzes FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_quiz_questions_updated_at BEFORE UPDATE ON quiz_questions FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_deadlines_updated_at BEFORE UPDATE ON deadlines FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_deadline_extensions_updated_at BEFORE UPDATE ON deadline_extensions FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_notifications_updated_at BEFORE UPDATE ON notifications FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_fee_structures_updated_at BEFORE UPDATE ON fee_structures FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_invoices_updated_at BEFORE UPDATE ON invoices FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_payments_updated_at BEFORE UPDATE ON payments FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_student_accounts_updated_at BEFORE UPDATE ON student_accounts FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();