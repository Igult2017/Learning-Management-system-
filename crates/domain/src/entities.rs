/// Password hash
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordHash {
    pub hash: String,
}

/// Phone number
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneNumber {
    pub number: String,
}

/// Grade letter (A, B, C, D, F)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "uppercase")]
pub enum GradeLetter {
    A,
    B,
    C,
    D,
    F,
}

/// Grade with score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grade {
    pub letter: GradeLetter,
    pub score: f64,
    pub max_score: f64,
}

/// Money amount
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    pub amount: i64, // in cents/smallest unit
    pub currency: String,
}

/// Percentage value (0-100)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Percentage {
    pub value: f64,
}

/// Lesson progress status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum LessonProgressStatus {
    NotStarted,
    InProgress,
    Completed,
    Skipped,
}

/// Attendance status summary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}