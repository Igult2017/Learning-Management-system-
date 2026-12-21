'use client';

interface GradeItem {
  id: string;
  courseName: string;
  courseCode: string;
  assignmentTitle: string;
  grade: string;
  score: number;
  maxScore: number;
  gradedAt: string;
  feedback?: string;
}

export default function GradesPage() {
  const [grades, setGrades] = useState<GradeItem[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const mockGrades: GradeItem[] = [
      {
        id: 'g-1',
        courseName: 'Introduction to Computer Science',
        courseCode: 'CS101',
        assignmentTitle: 'Assignment 1: Hello World',
        grade: 'B+',
        score: 87,
        maxScore: 100,
        gradedAt: new Date(Date.now() - 86400000 * 3).toISOString(),
        feedback: 'Good work on HTML structure. Consider adding more semantic elements.',
      },
      {
        id: 'g-2',
        courseName: 'Introduction to Computer Science',
        courseCode: 'CS101',
        assignmentTitle: 'Quiz 1: Basic Syntax',
        grade: 'A',
        score: 94,
        maxScore: 100,
        gradedAt: new Date(Date.now() - 86400000 * 5).toISOString(),
        feedback: 'Excellent work! You have a strong grasp of basic syntax.',
      },
      {
        id: 'g-3',
        courseName: 'Web Development Fundamentals',
        courseCode: 'CS301',
        assignmentTitle: 'Assignment 2: CSS Styling',
        grade: 'B-',
        score: 78,
        maxScore: 100,
        gradedAt: new Date(Date.now() - 86400000 * 1).toISOString(),
        feedback: 'Good use of CSS selectors. Consider organizing your CSS more logically.',
      },
    ];
    setGrades(mockGrades);
    setLoading(false);
  }, []);

  const getGradeColor = (grade: string) => {
    switch (grade.charAt(0)) {
      case 'A': return 'grade-a';
      case 'B': return 'grade-b';
      case 'C': return 'grade-c';
      case 'D': return 'grade-d';
      default: return 'grade-f';
    }
  };

  const calculateAverage = () => {
    if (grades.length === 0) return 0;
    const total = grades.reduce((sum, g) => sum + g.score, 0);
    const max = grades.reduce((sum, g) => sum + g.maxScore, 0);
    return Math.round((total / max) * 100);
  };

  return (
    <div className="grades-page">
      <div className="dashboard-header">
        <div className="header-content">
          <div className="header-content">
            <div className="user-info">
              <h1>My Grades</h2>
              <p>View your grades across all courses.</p>
            </div>
          </div>
          <div className="grade-summary">
            <div className="summary-card">
              <h3>{calculateAverage()}%</h3>
              <p>Overall Grade</p>
            </div>
            <div className="summary-card">
              <h3>{grades.length}</h3>
              <p>Assignments Graded</p>
            </div>
            <div className="summary-card">
              <h3>${grades.filter(g => g.grade.charAt(0) === 'A').length}</h3>
              <p>A Grades</p>
            </div>
          </div>
        </div>
      </div>

      <div className="grades-content">
        <section className="grades-section">
          <div className="grades-list">
            {grades.length === 0 ? (
              <div className="empty-state">
                <p>No grades yet.</p>
              </div>
            ) : (
              grades.map((g) => (
                <div key={g.id} className="grade-card">
                  <div className="grade-info">
                    <h3>{g.courseName}</h3>
                    <p>{g.assignmentTitle}</p>
                    <p>{g.courseCode}</p>
                  </div>
                  <div className="grade-detail">
                    <span className={`grade-badge ${getGradeColor(g.grade)}`}>
                      {g.grade}
                    </span>
                    <div className="score-info">
                      <span>{g.score} / {g.maxScore}</span>
                      <span>(${Math.round((g.score / g.maxScore) * 100)}%)</span>
                    </div>
                  </div>
                  <div className="grade-footer">
                    <small>Graded: {new Date(g.gradedAt).toLocaleDateString()}</small>
                    {g.feedback && <span className="feedback-badge">💬 Feedback</span>}
                  </div>
                </div>
              ))}
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}

function getGradeColor(grade: string): string {
  switch (grade.charAt(0)) {
    case 'A': return 'grade-a';
    case 'B': return 'grade-b';
    case 'C': return 'grade-c';
    case 'D': return 'grade-d';
    default: return 'grade-f';
  }
}