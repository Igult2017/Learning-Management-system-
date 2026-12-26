// Re-export all API types and functions from sub-modules.

// Client
export { apiFetch, tokenStore, decodeJwtPayload, jwtSubject } from "./client";

// Auth
export type { UserRole, Me, AuthResponse, AuthResult } from "./auth";
export { login, logout } from "./auth";

// Admin
export type {
  AdminStats,
  User,
  Student,
  StudentCreateData,
  Instructor,
  InstructorCreateData,
  Parent,
  ParentCreateData,
  Department,
  DepartmentCreateData,
  CourseData,
  CourseCreateData,
  AcademicYear,
  AcademicYearCreateData,
  Semester,
  SemesterCreateData,
  FeeStructure,
  FeeStructureCreateData,
  Invoice,
  InvoiceCreateData,
  Payment,
  PaymentCreateData,
  Receipt,
  Announcement,
  AnnouncementCreateData,
  MessageTemplate,
  MessageTemplateCreateData,
  CommunicationHistory,
} from "./admin";
export {
  getAdminStats,
  listUsers,
  listStudents,
  createStudent,
  getStudent,
  updateStudentStatus,
  listInstructors,
  createInstructor,
  getInstructor,
  updateInstructorStatus,
  listParents,
  createParent,
  getParent,
  listDepartments,
  createDepartment,
  listCourses,
  createCourse,
  listAcademicYears,
  createAcademicYear,
  listSemesters,
  createSemester,
  listFeeStructures,
  createFeeStructure,
  listInvoices,
  createInvoice,
  listPayments,
  createPayment,
  listReceipts,
  listAnnouncements,
  createAnnouncement,
  listMessageTemplates,
  createMessageTemplate,
  listCommunicationHistory,
  sendCommunication,
} from "./admin";

// Student
export type {
  StudentCourse,
  StudentGrade,
  StudentMaterial,
  StudentAssignment,
  StudentDiscussionThread,
  StudentDiscussionPost,
} from "./student";
export {
  listStudentCourses,
  getStudentCourse,
  listStudentGrades,
  listStudentMaterials,
  listStudentAssignments,
  submitAssignment,
  listStudentDiscussionThreads,
  createDiscussionThread,
  listDiscussionPosts,
  createDiscussionPost,
} from "./student";
