# College LMS - Remaining Implementation Plan

## Overview
The project has solid architecture (domain, services, routes, schema) but **~95% of handler implementations are missing**. This plan covers completing all missing implementations.

## Current Status
- ✅ Domain models, schema, services, routes definitions
- ✅ Next.js frontend (homepage only)
- ❌ **26/28 handler modules missing** (~230 API routes)
- ❌ Middleware, State, Infrastructure implementations
- ❌ Frontend pages (dashboard, Canvas, course detail, etc.)
- ❌ Tests, Deployment configs

---

## Phase 1: Core Infrastructure & Middleware (Week 1)

### 1.1 Middleware Implementation
- [ ] `apps/api/src/middleware.rs` - Complete auth middleware
  - JWT validation with token store
  - Role-based authorization middleware
  - Rate limiting middleware
  - Request logging middleware
  - CORS headers middleware

### 1.2 Application State
- [ ] `apps/api/src/state.rs` - Complete AppState struct
  - All repository dependencies
  - All service dependencies
  - External service clients (email, SMS, S3, Redis)
  - Helper methods for common operations

### 1.3 Infrastructure Implementations
- [ ] `crates/infrastructure/src/auth.rs` - AuthServiceImpl, JwtService, TokenStoreImpl
- [ ] `crates/infrastructure/src/cache.rs` - RedisCache implementation
- [ ] `crates/infrastructure/src/email.rs` - EmailServiceImpl
- [ ] `crates/infrastructure/src/sms.rs` - SmsServiceImpl
- [ ] `crates/infrastructure/src/file.rs` - S3Storage implementation
- [ ] `crates/infrastructure/src/health.rs` - HealthCheck implementation

### 1.4 Repository Implementations (Priority Order)
- [ ] UserRepositoryImpl
- [ ] StudentRepositoryImpl
- [ ] CourseRepositoryImpl
- [ ] AssignmentRepositoryImpl
- [ ] ExaminationRepositoryImpl
- [ ] QuizRepositoryImpl
- [ ] DeadlineRepositoryImpl
- [ ] AttendanceRepositoryImpl
- [ ] NotificationRepositoryImpl
- [ ] Finance repositories (FeeStructure, Invoice, Payment, Receipt)
- [ ] Remaining repositories...

---

## Phase 2: Handler Implementations (Week 2-3)

### 2.1 Core Domain Handlers
| Handler | Routes | Priority |
|---------|--------|----------|
| `users.rs` | 6 routes | HIGH |
| `students.rs` | 13 routes | HIGH |
| `lecturers.rs` | 8 routes | HIGH |
| `courses.rs` | ✅ Done | - |
| `modules.rs` | 9 routes | HIGH |
| `lessons.rs` | 12 routes | HIGH |
| `materials.rs` | 6 routes | MEDIUM |
| `announcements.rs` | 7 routes | MEDIUM |

### 2.2 Assessment Handlers
| Handler | Routes | Priority |
|---------|--------|----------|
| `assignments.rs` | 19 routes | HIGH |
| `examinations.rs` | 24 routes | HIGH |
| `quizzes.rs` | 19 routes | HIGH |
| `question_bank.rs` | 8 routes | MEDIUM |
| `deadlines.rs` | 13 routes | HIGH |
| `grades.rs` | 15 routes | HIGH |

### 2.3 Academic & Admin Handlers
| Handler | Routes | Priority |
|---------|--------|----------|
| `attendance.rs` | 14 routes | HIGH |
| `finance.rs` | 23 routes | HIGH |
| `deadlines.rs` | 13 routes | HIGH |
| `calendar.rs` | 9 routes | MEDIUM |
| `grades.rs` | 15 routes | HIGH |

### 2.4 Support Handlers
| Handler | Routes | Priority |
|---------|--------|----------|
| `notifications.rs` | 16 routes | MEDIUM |
| `files.rs` | 12 routes | MEDIUM |
| `faculties.rs` | 7 routes | LOW |
| `departments.rs` | 9 routes | LOW |
| `programs.rs` | 9 routes | LOW |
| `academic_years.rs` | 9 routes | LOW |
| `semesters.rs` | 7 routes | LOW |
| `question_bank.rs` | 8 routes | MEDIUM |

---

## Phase 3: Frontend Pages (Week 3-4)

### 3.1 Authentication Pages
- [ ] `(auth)/login/page.tsx` - Login form with validation
- [ ] `(auth)/forgot-password/page.tsx` - Forgot password
- [ ] `(auth)/reset-password/page.tsx` - Reset password
- [ ] `(auth)/verify-email/page.tsx` - Email verification

### 3.2 Student Dashboard
- [ ] `(dashboard)/student/page.tsx` - Student dashboard with course cards
- [ ] `(dashboard)/student/courses/[id]/page.tsx` - Course detail with modules/lessons
- [ ] `(dashboard)/student/assignments/page.tsx` - Assignments list
- [ ] `(dashboard)/student/assignments/[id]/page.tsx` - Assignment detail + submit
- [ ] `(dashboard)/student/exams/[id]/page.tsx` - Exam taking interface
- [ ] `(dashboard)/student/grades/page.tsx` - Grades view
- [ ] `(dashboard)/student/calendar/page.tsx` - Calendar view
- [ ] `(dashboard)/student/attendance/page.tsx` - Attendance view

### 3.3 Lecturer Dashboard
- [ ] `(dashboard)/lecturer/page.tsx` - Lecturer dashboard
- [ ] `(dashboard)/lecturer/courses/[id]/page.tsx` - Course management
- [ ] `(dashboard)/lecturer/assignments/[id]/page.tsx` - Assignment grading
- [ ] `(dashboard)/lecturer/exams/[id]/page.tsx` - Exam creation/grading
- [ ] `(dashboard)/lecturer/grades/page.tsx` - Gradebook

### 3.4 Admin/Registrar Pages
- [ ] `(dashboard)/admin/users/page.tsx` - User management
- [ ] `(dashboard)/admin/students/page.tsx` - Student management
- [ ] `(dashboard)/admin/courses/page.tsx` - Course management
- [ ] `(dashboard)/admin/reports/page.tsx` - Reports

### 3.4 Canvas Integration
- [ ] `(dashboard)/canvas/page.tsx` - Canvas LMS iframe/proxy
- [ ] Canvas SSO integration

---

## Phase 4: Testing & Quality (Week 4)

### 4.1 Backend Tests
- [ ] Unit tests for domain services
- [ ] Integration tests for API endpoints
- [ ] Repository tests with testcontainers
- [ ] Auth flow tests

### 4.2 Frontend Tests
- [ ] Component tests (React Testing Library)
- [ ] E2E tests (Playwright)
- [ ] Form validation tests

### 4.3 Performance & Security
- [ ] Load testing (k6)
- [ ] Security testing (OWASP ZAP)
- [ ] SQL injection prevention verification
- [ ] XSS/CSRF protection verification

---

## Phase 5: Deployment & Documentation (Week 5)

### 5.1 Production Deployment
- [ ] Docker production builds
- [ ] Kubernetes/ECS deployment configs
- [ ] SSL/TLS configuration
- [ ] Database migration strategy
- [ ] Backup/restore procedures

### 5.2 Documentation
- [ ] API documentation (OpenAPI/Swagger)
- [ ] Deployment guide
- [ ] Developer onboarding guide
- [ ] User manuals

---

## Execution Strategy

### Immediate Next Steps (This Session):
1. Create middleware.rs with complete auth middleware
2. Create state.rs with complete AppState
3. Implement UserRepositoryImpl
4. Create auth handlers (register, login, logout, refresh, me)
5. Create users handler (CRUD)
6. Create students handler (CRUD + enrollments)

### Parallel Workstreams:
- **Stream A**: Backend handlers (me)
- **Stream B**: Frontend pages (can start after auth works)
- **Stream C**: Infrastructure (can be done in parallel)

### Definition of Done for Each Handler:
- [ ] All routes from routes.rs implemented
- [ ] Input validation with Zod/validator
- [ ] Proper error handling (ApiError)
- [ ] Authorization checks
- [ ] Audit logging
- [ ] Unit tests
- [ ] Integration test

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Build/linker issues | Use Codespaces/Gitpod for development |
| Scope creep | Strict adherence to route definitions |
| Time estimates | Track velocity, adjust weekly |
| Integration issues | Contract-first development (types first) |

---

## Success Criteria
- [ ] All 250+ API routes return 200/201/400/401/403/404 appropriately
- [ ] Frontend renders all pages without console errors
- [ ] Auth flow works end-to-end (register → login → access protected)
- [ ] Student can enroll, submit assignment, take exam, see grades
- [ ] Lecturer can create course, assignment, exam, grade submissions
- [ ] Admin can manage users, courses, generate reports
- [ ] All tests pass (unit >80%, integration >70%)
- [ ] Load test: 1000 concurrent users
- [ ] Security scan: 0 critical/high vulnerabilities