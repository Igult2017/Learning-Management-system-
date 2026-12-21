-- Certificates Tables
-- Migration: 20240103000003_certificates

CREATE TYPE certificate_status AS ENUM (
    'draft',
    'issued',
    'revoked',
    'expired'
);

-- Certificate Templates
CREATE TABLE certificate_templates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    institution_id UUID,
    name VARCHAR(200) NOT NULL,
    description TEXT,
    template_html TEXT NOT NULL,
    template_css TEXT,
    fields JSONB NOT NULL DEFAULT '{}',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_templates_institution ON certificate_templates(institution_id);

-- Certificates
CREATE TABLE certificates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    course_id UUID REFERENCES courses(id) ON DELETE SET NULL,
    program_id UUID REFERENCES programs(id) ON DELETE SET NULL,
    template_id UUID REFERENCES certificate_templates(id) ON DELETE SET NULL,
    certificate_number VARCHAR(100) NOT NULL UNIQUE,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    status certificate_status NOT NULL DEFAULT 'issued',
    issued_by UUID REFERENCES users(id) ON DELETE SET NULL,
    verification_hash VARCHAR(255) NOT NULL,
    qr_code_data TEXT,
    pdf_url TEXT,
    metadata JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_certificates_student ON certificates(student_id);
CREATE INDEX idx_certificates_course ON certificates(course_id);
CREATE INDEX idx_certificates_program ON certificates(program_id);
CREATE INDEX idx_certificates_number ON certificates(certificate_number);
CREATE INDEX idx_certificates_status ON certificates(status);
CREATE INDEX idx_certificates_issued ON certificates(issued_at);

-- Certificate Verification Logs
CREATE TABLE certificate_verifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    certificate_id UUID NOT NULL REFERENCES certificates(id) ON DELETE CASCADE,
    verified_by_ip INET,
    verified_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    result BOOLEAN NOT NULL
);

CREATE INDEX idx_verifications_certificate ON certificate_verifications(certificate_id);
CREATE INDEX idx_verifications_at ON certificate_verifications(verified_at);

-- Updated at triggers
CREATE TRIGGER update_certificate_templates_updated_at BEFORE UPDATE ON certificate_templates FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_certificates_updated_at BEFORE UPDATE ON certificates FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();