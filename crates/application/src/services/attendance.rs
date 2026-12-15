//! Attendance Management Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};

/// Attendance Service
#[async_trait]
pub trait AttendanceService: Send + Sync {
    async fn record_attendance(&self, cmd: RecordAttendanceCommand) -> DomainResult<AttendanceRecord>;
    async fn bulk_record_attendance(&self, cmd: BulkRecordAttendanceCommand) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_attendance(&self, id: EntityId) -> DomainResult<AttendanceRecord>;
    async fn update_attendance(&self, id: EntityId, cmd: UpdateAttendanceCommand) -> DomainResult<AttendanceRecord>;
    async fn delete_attendance(&self, id: EntityId) -> DomainResult<()>;
    async fn list_attendance(&self, params: AttendanceListParams) -> DomainResult<PaginatedResult<AttendanceRecord>>;
    async fn get_student_attendance(&self, student_id: EntityId, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_course_attendance(&self, course_id: EntityId, date: NaiveDate) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_student_attendance_summary(&self, student_id: EntityId, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<AttendanceSummary>;
    async fn get_course_attendance_summary(&self, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<CourseAttendanceSummary>;
    async fn get_low_attendance_students(&self, course_id: EntityId, threshold: Percentage) -> DomainResult<Vec<LowAttendanceStudent>>;
    async fn generate_attendance_report(&self, course_id: EntityId, params: AttendanceReportParams) -> DomainResult<AttendanceReport>;

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordAttendanceCommand {
    pub course_id: EntityId,
    pub student_id: EntityId,
    pub session_date: NaiveDate,
    pub session_time: NaiveTime,
    pub status: AttendanceStatus,
    pub recorded_by: EntityId,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BulkRecordAttendanceCommand {
    pub course_id: EntityId,
    pub session_date: NaiveDate,
    pub session_time: NaiveTime,
    pub records: Vec<BulkAttendanceRecord>,
    pub recorded_by: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BulkAttendanceRecord {
    pub student_id: EntityId,
    pub status: AttendanceStatus,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAttendanceCommand {
    pub status: Option<AttendanceStatus>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttendanceListParams {
    pub pagination: Pagination,
    pub filters: AttendanceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AttendanceFilters {
    pub course_id: Option<EntityId>,
    pub student_id: Option<EntityId>,
    pub status: Option<AttendanceStatus>,
    pub recorded_by: Option<EntityId>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttendanceDateRangeParams {
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttendanceReportParams {
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub format: ExportFormat,
    pub include_details: bool,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttendanceSummary {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub course_id: EntityId,
    pub course_code: String,
    pub course_name: String,
    pub total_sessions: u32,
    pub attended_sessions: u32,
    pub absent_sessions: u32,
    pub late_sessions: u32,
    pub excused_sessions: u32,
    pub attendance_percentage: f32,
    pub is_below_threshold: bool,
    pub threshold: Percentage,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseAttendanceSummary {
    pub course_id: EntityId,
    pub course_code: String,
    pub course_name: String,
    pub total_students: u32,
    pub total_sessions: u32,
    pub average_attendance: f32,
    pub students_below_threshold: u32,
    pub threshold: Percentage,
    pub session_breakdown: Vec<SessionAttendance>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionAttendance {
    pub date: NaiveDate,
    pub present: u32,
    pub absent: u32,
    pub late: u32,
    pub excused: u32,
    pub attendance_rate: f32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LowAttendanceStudent {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub attendance_percentage: f32,
    pub threshold: Percentage,
    pub missed_sessions: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttendanceReport {
    pub course_id: EntityId,
    pub course_code: String,
    pub course_name: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub total_students: u32,
    pub total_sessions: u32,
    pub average_attendance: f32,
    pub student_details: Vec<StudentAttendanceDetail>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentAttendanceDetail {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub sessions_attended: u32,
    pub sessions_missed: u32,
    pub attendance_percentage: f32,
    pub status: AttendanceStatusSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}