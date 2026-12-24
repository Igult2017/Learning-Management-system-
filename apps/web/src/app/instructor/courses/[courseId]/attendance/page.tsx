"use client";

import { useEffect, useState } from "react";

interface StudentAttendance {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  participated: boolean;
  participation_points: number;
  missed_points: number;
  notified: boolean;
}

export default function AttendancePage() {
  const [date, setDate] = useState<string>(
    new Date().toISOString().split("T")[0],
  );
  const [students, setStudents] = useState<StudentAttendance[]>([]);
  const [loading, setLoading] = useState(false);
  const [notifying, setNotifying] = useState(false);

  useEffect(() => {
    loadAttendance();
  }, [date]);

  const loadAttendance = async () => {
    setLoading(true);
    try {
      setStudents([
        {
          id: "s1",
          student_id: "STU001",
          student_name: "Alice Johnson",
          student_email: "alice@university.edu",
          participated: true,
          participation_points: 10,
          missed_points: 0,
          notified: false,
        },
        {
          id: "s2",
          student_id: "STU002",
          student_name: "Bob Smith",
          student_email: "bob@university.edu",
          participated: false,
          participation_points: 0,
          missed_points: 10,
          notified: false,
        },
        {
          id: "s3",
          student_id: "STU003",
          student_name: "Carol Williams",
          student_email: "carol@university.edu",
          participated: true,
          participation_points: 10,
          missed_points: 0,
          notified: false,
        },
        {
          id: "s4",
          student_id: "STU004",
          student_name: "David Brown",
          student_email: "david@university.edu",
          participated: false,
          participation_points: 0,
          missed_points: 10,
          notified: false,
        },
        {
          id: "s5",
          student_id: "STU005",
          student_name: "Eve Davis",
          student_email: "eve@university.edu",
          participated: true,
          participation_points: 10,
          missed_points: 0,
          notified: false,
        },
      ]);
    } finally {
      setLoading(false);
    }
  };

  const toggleParticipation = (studentId: string) => {
    setStudents((prev) =>
      prev.map((s) =>
        s.id === studentId ? { ...s, participated: !s.participated } : s,
      ),
    );
  };

  const notifyMissed = async () => {
    setNotifying(true);
    try {
      const missedStudents = students.filter((s) => !s.participated);
      console.log("Notifying missed students:", missedStudents);
      setStudents((prev) =>
        prev.map((s) => (!s.participated ? { ...s, notified: true } : s)),
      );
    } finally {
      setNotifying(false);
    }
  };

  const participatedCount = students.filter((s) => s.participated).length;
  const missedCount = students.filter((s) => !s.participated).length;

  return (
    <div className="attendance-page">
      <div className="page-header">
        <h1>Class Attendance</h1>
        <div className="header-actions">
          <input
            type="date"
            value={date}
            onChange={(e) => setDate(e.target.value)}
          />
        </div>
      </div>

      <div className="attendance-summary">
        <div className="stat-card">
          <h3>Total Students</h3>
          <span className="stat-value">{students.length}</span>
        </div>
        <div className="stat-card stat-participated">
          <h3>Participated</h3>
          <span className="stat-value">{participatedCount}</span>
        </div>
        <div className="stat-card stat-missed">
          <h3>Missed</h3>
          <span className="stat-value">{missedCount}</span>
        </div>
        <div className="stat-card stat-action">
          <button
            className="btn btn-warning"
            onClick={notifyMissed}
            disabled={notifying || missedCount === 0}
          >
            {notifying
              ? "Sending..."
              : `Notify ${missedCount} Missed Student(s)`}
          </button>
        </div>
      </div>

      <div className="students-table">
        <table>
          <thead>
            <tr>
              <th>Student</th>
              <th>Email</th>
              <th>Participated</th>
              <th>Points Earned</th>
              <th>Points Missed</th>
              <th>Notified</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {loading ? (
              <tr>
                <td colSpan={7}>Loading attendance...</td>
              </tr>
            ) : (
              students.map((student) => (
                <tr
                  key={student.id}
                  className={!student.participated ? "missed" : ""}
                >
                  <td>
                    <strong>{student.student_name}</strong>
                    <br />
                    <span className="student-id">{student.student_id}</span>
                  </td>
                  <td>{student.student_email}</td>
                  <td>
                    <span
                      className={`participation-badge ${student.participated ? "yes" : "no"}`}
                    >
                      {student.participated ? "Yes" : "No"}
                    </span>
                  </td>
                  <td>
                    <span className="points">
                      {student.participation_points}
                    </span>
                  </td>
                  <td>
                    <span className="points missed">
                      {student.missed_points}
                    </span>
                  </td>
                  <td>
                    <span
                      className={`notify-badge ${student.notified ? "notified" : "pending"}`}
                    >
                      {student.notified ? "Notified" : "Pending"}
                    </span>
                  </td>
                  <td>
                    <button
                      className={`btn btn-toggle ${student.participated ? "btn-secondary" : "btn-primary"}`}
                      onClick={() => toggleParticipation(student.id)}
                    >
                      {student.participated ? "Mark Absent" : "Mark Present"}
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {missedCount > 0 && (
        <div className="notify-info">
          <p>
            {missedCount} student(s) missed today's session. They will be
            notified about what they missed and the points they lost.
          </p>
        </div>
      )}
    </div>
  );
}
