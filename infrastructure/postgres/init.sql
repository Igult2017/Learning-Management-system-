-- College LMS Database Initialization
-- This script runs on first database creation

-- Enable required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "citext";

-- Set timezone
SET timezone = 'UTC';

-- Create custom types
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

-- Create updated_at trigger function
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Grant permissions
GRANT ALL PRIVILEGES ON DATABASE college_lms TO postgres;