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
  AdminManualEnrollmentRequest,
  AdminManualEnrollmentResponse,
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
  getCourse,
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
  adminManualEnroll,
} from "./admin";

// Student
export type {
  StudentCourse,
  StudentGrade,
  StudentMaterial,
  StudentAssignment,
  StudentDiscussionThread,
  StudentDiscussionPost,
  StudentApplicationStatus,
  StudentPaymentVerifyData,
  StudentSetPasswordData,
  StudentAnnouncement,
  StudentNotification,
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
  getStudentApplicationStatus,
  studentVerifyPayment,
  studentSetPassword,
  listStudentAnnouncements,
  listStudentNotifications,
  markNotificationAsRead,
  markAllNotificationsAsRead,
  getUnreadNotificationCount,
} from "./student";

// Bank (Question Bank)
export type {
  Question,
  QuestionBank,
  QuestionBankQuestion,
  QuestionCreateData,
  QuestionBankCreateData,
  AddQuestionToBankData,
} from "./bank";
export {
  listQuestions,
  createQuestion,
  getQuestion,
  updateQuestion,
  deleteQuestion,
  listQuestionBanks,
  createQuestionBank,
  getQuestionBank,
  updateQuestionBank,
  deleteQuestionBank,
  listQuestionsInBank,
  addQuestionToBank,
  removeQuestionFromBank,
  addQuestionToLibrary,
} from "./bank";

// AI Integration
export type {
  AIProvider,
  AIProviderConfig,
  AIQuestionGenerationRequest,
  AIQuestionGenerationResponse,
  AIBulkMarkingRequest,
  AIBulkMarkingResponse,
  AIPracticeExerciseRequest,
  AIPracticeExerciseResponse,
  AIUsageLog,
} from "./ai";
export {
  listAIProviders,
  configureAIProvider,
  updateAIProvider,
  deleteAIProvider,
  testAIProvider,
  generateQuestions,
  bulkMarkSubmissions,
  generatePracticeExercise,
  listAIUsageLogs,
} from "./ai";

// Payment (Pesapal)
export type {
  PesapalConfig,
  PesapalTokenResponse,
  PesapalOrderRequest,
  PesapalOrderResponse,
  PesapalTransactionStatus,
  InvoicePayment,
  StudentAccountBalance,
} from "./payment";
export {
  getPesapalAccessToken,
  createPesapalOrder,
  queryTransactionStatus,
  registerIPN,
  getStudentAccountBalance,
  listStudentInvoices,
  createInvoicePayment,
  createPesapalPayment,
  verifyPesapalPayment,
  listPayments,
} from "./payment";

// Parent
export type {
  ParentStudent,
  ParentChild,
  ParentDashboard,
  ParentInvoice,
  ParentGrade,
  ParentCreateData,
} from "./parent";
export {
  getParentDashboard,
  listParentChildren,
  listParentInvoices,
  listParentGrades,
  createParent,
} from "./parent";

// Group and Discussion API
export type {
  Group,
  GroupMember,
  GroupDiscussion,
  GroupDiscussionPost,
  LatePenalty,
  DiscussionSettings,
  GroupCreateData,
  GroupMemberCreateData,
  GroupDiscussionCreateData,
  GroupDiscussionPostCreateData,
  DiscussionSettingsCreateData,
  LatePenaltyCreateData,
} from "./group";
export {
  listGroups,
  createGroup,
  getGroup,
  updateGroup,
  deleteGroup,
  listGroupMembers,
  addGroupMember,
  removeGroupMember,
  listGroupDiscussions,
  createGroupDiscussion,
  getGroupDiscussion,
  updateGroupDiscussion,
  deleteGroupDiscussion,
  listDiscussionPosts,
  createDiscussionPost,
  updateDiscussionPost,
  deleteDiscussionPost,
  listLatePenalties,
  createLatePenalty,
  getLatePenalty,
  listDiscussionSettings,
  createDiscussionSettings,
  updateDiscussionSettings,
} from "./group";

// Instructor API
export type {
  InstructorCourse,
  InstructorStudent,
  InstructorCommunication,
  SendInstructorCommunicationData,
  InstructorCommunicationTemplate,
  InstructorCommunicationTemplateCreateData,
  InstructorAssignment,
  InstructorAssignmentDetails,
  InstructorAssignmentSubmission,
  NonSubmitter,
} from "./instructor";
export {
  listInstructorCourses,
  listCourseStudents,
  listAllInstructorStudents,
  sendInstructorCommunication,
  listInstructorCommunicationHistory,
  listInstructorCommunicationTemplates,
  createInstructorCommunicationTemplate,
  listInstructorAssignments,
  getInstructorAssignment,
  listInstructorAssignmentSubmissions,
  getNonSubmitters,
  contactNonSubmitters,
  listInstructorAssignmentDiscussions,
  createInstructorAssignment,
} from "./instructor";

// Worker API
export type {
  Worker,
  WorkerDashboard,
  WorkerTask,
  WorkerScheduleItem,
  WorkerProfile,
  WorkerTaskUpdateData,
} from "./worker";
export {
  getWorkerDashboard,
  getWorkerProfile,
  updateWorkerProfile,
  listWorkerTasks,
  updateWorkerTask,
  listWorkerSchedule,
  listWorkerNotifications,
} from "./worker";

// Finance API
export type {
  FeeStructure,
  FeeStructureCreateData,
  Invoice,
  InvoiceCreateData,
  Payment,
  PaymentCreateData,
  Receipt,
  FinancialReport,
  StudentAccount,
} from "./finance";
export {
  listFeeStructures,
  createFeeStructure,
  listInvoices,
  generateInvoices,
  listPayments,
  recordPayment,
  listReceipts,
  getFinancialReport,
  listStudentAccounts,
  getStudentBalance,
  getOutstandingInvoices,
  generateReceipt,
  processRefund,
  applyFeeWaiver,
  exportFinancialData,
} from "./finance";

// Blog API
export type {
  BlogPost,
  BlogPostCreateData,
  BlogPostUpdateData,
  BlogPostListParams,
  PaginatedBlogPosts,
} from "./blog";
export {
  listPublishedBlogPosts,
  listBlogPosts,
  getBlogPost,
  getBlogPostBySlug,
  createBlogPost,
  updateBlogPost,
  deleteBlogPost,
  publishBlogPost,
  archiveBlogPost,
  listInstructorBlogPosts,
  createInstructorBlogPost,
} from "./blog";

// AI API
export type {
  AIGenerateAssignmentRequest,
  AIGenerateAssignmentResponse,
  AIGenerateQuestionsRequest,
  AIGenerateQuestionsResponse,
  AIGenerateClassRequest,
  AIBulkMarkRequest,
} from "./ai";
export {
  generateAssignmentWithAI,
  generateQuestionsWithAI,
  generateClassWithAI,
  generatePracticeWithAI,
  bulkMarkWithAI,
  summarizeMaterialsWithAI,
  createLessonPlanWithAI,
  generateCourseWithAI,
} from "./ai";
