use crate::errors::DomainError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use ulid::Ulid;
use validator::Validate;

/// Unique identifier for all entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub Ulid);

impl EntityId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }

    pub fn from_ulid(ulid: Ulid) -> Self {
        Self(ulid)
    }

    pub fn parse(s: &str) -> Result<Self, DomainError> {
        Ulid::from_str(s)
            .map(Self)
            .map_err(|_| DomainError::InvalidId(s.to_string()))
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<EntityId> for Ulid {
    fn from(id: EntityId) -> Self {
        id.0
    }
}

impl From<Ulid> for EntityId {
    fn from(ulid: Ulid) -> Self {
        Self(ulid)
    }
}

impl From<uuid::Uuid> for EntityId {
    fn from(uuid: uuid::Uuid) -> Self {
        Self(Ulid::from_bytes(uuid.into_bytes()))
    }
}

impl From<EntityId> for uuid::Uuid {
    fn from(id: EntityId) -> Self {
        uuid::Uuid::from_bytes(id.0.to_bytes())
    }
}

impl From<&EntityId> for uuid::Uuid {
    fn from(id: &EntityId) -> Self {
        uuid::Uuid::from_bytes(id.0.to_bytes())
    }
}

impl sqlx::Type<sqlx::Postgres> for EntityId {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <uuid::Uuid as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for EntityId {
    fn decode(
        value: sqlx::postgres::PgValueRef<'r>,
    ) -> Result<Self, Box<dyn std::error::Error + 'static + Send + Sync>> {
        let uuid: uuid::Uuid = sqlx::Decode::decode(value)?;
        Ok(Self::from(uuid))
    }
}

impl sqlx::Encode<'_, sqlx::Postgres> for EntityId {
    fn encode_by_ref(
        &self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + 'static + Send + Sync>> {
        let uuid: uuid::Uuid = self.into();
        sqlx::Encode::encode_by_ref(&uuid, buf)
    }
}

/// Email value object with validation
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Email(String);

impl Email {
    pub fn new(email: String) -> Result<Self, DomainError> {
        let email = email.trim().to_lowercase();
        if !Self::is_valid(&email) {
            return Err(DomainError::InvalidEmail(email));
        }
        Ok(Self(email))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_valid(email: &str) -> bool {
        email.contains('@') && email.contains('.') && email.len() <= 254
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Email> for String {
    fn from(email: Email) -> Self {
        email.0
    }
}

/// Password hash value object
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn new(hash: String) -> Result<Self, DomainError> {
        if hash.is_empty() {
            return Err(DomainError::InvalidPasswordHash);
        }
        Ok(Self(hash))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Phone number value object
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PhoneNumber(String);

impl PhoneNumber {
    pub fn new(phone: String) -> Result<Self, DomainError> {
        let phone = phone.trim().replace([' ', '-', '(', ')'], "");
        if !Self::is_valid(&phone) {
            return Err(DomainError::InvalidPhoneNumber(phone));
        }
        Ok(Self(phone))
    }

    fn is_valid(phone: &str) -> bool {
        phone.len() >= 10
            && phone.len() <= 15
            && phone.chars().all(|c| c.is_ascii_digit() || c == '+')
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Student registration number
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RegistrationNumber(String);

impl RegistrationNumber {
    pub fn new(number: String) -> Result<Self, DomainError> {
        let number = number.trim().to_uppercase();
        if number.is_empty() || number.len() > 20 {
            return Err(DomainError::InvalidRegistrationNumber);
        }
        Ok(Self(number))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lecturer employee number
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmployeeNumber(String);

impl EmployeeNumber {
    pub fn new(number: String) -> Result<Self, DomainError> {
        let number = number.trim().to_uppercase();
        if number.is_empty() || number.len() > 20 {
            return Err(DomainError::InvalidEmployeeNumber);
        }
        Ok(Self(number))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Course code
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CourseCode(String);

impl CourseCode {
    pub fn new(code: String) -> Result<Self, DomainError> {
        let code = code.trim().to_uppercase();
        if code.is_empty() || code.len() > 15 {
            return Err(DomainError::InvalidCourseCode);
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Credit hours value object
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CreditHours(u8);

impl CreditHours {
    pub fn new(hours: u8) -> Result<Self, DomainError> {
        if hours == 0 || hours > 12 {
            return Err(DomainError::InvalidCreditHours);
        }
        Ok(Self(hours))
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl fmt::Display for CreditHours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Percentage value object (0-100)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct Percentage(u8);

impl Percentage {
    pub fn new(value: u8) -> Result<Self, DomainError> {
        if value > 100 {
            return Err(DomainError::InvalidPercentage);
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> u8 {
        self.0
    }

    pub fn as_f64(&self) -> f64 {
        self.0 as f64 / 100.0
    }
}

impl From<Percentage> for f64 {
    fn from(p: Percentage) -> Self {
        p.as_f64()
    }
}

impl fmt::Display for Percentage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}%", self.0)
    }
}

/// Money value object (stored in smallest currency unit, e.g., cents)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money {
    pub amount: i64,
    pub currency: String,
}

impl Money {
    pub fn new(amount: i64, currency: String) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::InvalidAmount);
        }
        Ok(Self { amount, currency })
    }

    pub fn zero(currency: String) -> Self {
        Self { amount: 0, currency }
    }

    pub fn amount(&self) -> i64 {
        self.amount
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub fn to_major(&self) -> f64 {
        self.amount as f64 / 100.0
    }

    pub fn from_major(major: f64, currency: String) -> Result<Self, DomainError> {
        let amount = (major * 100.0).round() as i64;
        Self::new(amount, currency)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2} {}", self.to_major(), self.currency)
    }
}

impl std::ops::Add for Money {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        if self.currency != other.currency {
            panic!("Cannot add Money with different currencies");
        }
        Self { amount: self.amount + other.amount, currency: self.currency }
    }
}

impl std::ops::Sub for Money {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        if self.currency != other.currency {
            panic!("Cannot subtract Money with different currencies");
        }
        Self { amount: self.amount - other.amount, currency: self.currency }
    }
}

/// Semester identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemesterId {
    pub academic_year_id: EntityId,
    pub semester_type: crate::enums::SemesterType,
}

/// Grade value object
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Grade {
    pub letter: GradeLetter,
    pub points: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GradeLetter {
    APlus,
    A,
    AMinus,
    BPlus,
    B,
    BMinus,
    CPlus,
    C,
    CMinus,
    DPlus,
    D,
    DMinus,
    F,
}

impl Grade {
    pub fn new(letter: GradeLetter, points: u8) -> Self {
        Self { letter, points }
    }

    pub fn from_percentage(percentage: Percentage) -> Self {
        let value = percentage.value();
        match value {
            97..=100 => Grade::new(GradeLetter::APlus, 4),
            93..=96 => Grade::new(GradeLetter::A, 4),
            90..=92 => Grade::new(GradeLetter::AMinus, 4),
            87..=89 => Grade::new(GradeLetter::BPlus, 3),
            83..=86 => Grade::new(GradeLetter::B, 3),
            80..=82 => Grade::new(GradeLetter::BMinus, 3),
            77..=79 => Grade::new(GradeLetter::CPlus, 2),
            73..=76 => Grade::new(GradeLetter::C, 2),
            70..=72 => Grade::new(GradeLetter::CMinus, 2),
            67..=69 => Grade::new(GradeLetter::DPlus, 1),
            63..=66 => Grade::new(GradeLetter::D, 1),
            60..=62 => Grade::new(GradeLetter::DMinus, 1),
            _ => Grade::new(GradeLetter::F, 0),
        }
    }
}

/// Time range value object
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
}

impl TimeRange {
    pub fn new(
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<Self, DomainError> {
        if start >= end {
            return Err(DomainError::InvalidTimeRange);
        }
        Ok(Self { start, end })
    }

    pub fn contains(&self, time: chrono::DateTime<chrono::Utc>) -> bool {
        time >= self.start && time <= self.end
    }

    pub fn duration(&self) -> chrono::Duration {
        self.end - self.start
    }
}

/// File metadata value object
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMetadata {
    pub original_name: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub checksum: String,
}

impl FileMetadata {
    pub fn new(
        original_name: String,
        content_type: String,
        size_bytes: u64,
        checksum: String,
    ) -> Result<Self, DomainError> {
        if size_bytes == 0 {
            return Err(DomainError::InvalidFileSize);
        }
        Ok(Self {
            original_name,
            content_type,
            size_bytes,
            checksum,
        })
    }
}

/// Pagination parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct Pagination {
    #[validate(range(min = 1, max = 1000))]
    pub page: i64,
    #[validate(range(min = 1, max = 100))]
    pub per_page: i64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 20,
        }
    }
}

impl Pagination {
    pub fn new(page: i64, per_page: i64) -> Result<Self, DomainError> {
        let pagination = Self { page, per_page };
        pagination
            .validate()
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        Ok(pagination)
    }

    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.per_page
    }

    pub fn limit(&self) -> i64 {
        self.per_page
    }
}

/// Sort parameters
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sort {
    pub field: String,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

impl Default for SortDirection {
    fn default() -> Self {
        Self::Asc
    }
}

/// Paginated result wrapper
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, page: u32, per_page: u32) -> Self {
        let total_pages = if per_page == 0 {
            0
        } else {
            ((total + per_page as u64 - 1) / per_page as u64) as u32
        };
        Self {
            items,
            total,
            page,
            per_page,
            total_pages,
        }
    }
}

/// Filter parameters for queries
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<EntityId>,
    pub academic_year_id: Option<EntityId>,
    pub semester_type: Option<crate::enums::SemesterType>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}
