"use client";

export default function RolesPage() {
  const roles = [
    {
      name: "Administrator",
      description:
        "Manages institution, users, courses, payments, and settings",
      permissions: "Full access",
    },
    {
      name: "Instructor",
      description:
        "Manages teaching, uploads materials, creates assignments, conducts assessments",
      permissions: "Teaching access",
    },
    {
      name: "Parent",
      description:
        "Monitors child, views results, views attendance, views fee statements",
      permissions: "Read-only access",
    },
  ];

  return (
    <div className="admin-page roles-page">
      <div className="page-header">
        <div className="header-content">
          <h1>User Roles & Permissions</h1>
          <p>
            Manage administrator, instructor, and parent roles and permissions.
          </p>
        </div>
      </div>

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Role</th>
              <th>Description</th>
              <th>Permissions</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {roles.map((role) => (
              <tr key={role.name}>
                <td>
                  <strong>{role.name}</strong>
                </td>
                <td>{role.description}</td>
                <td>{role.permissions}</td>
                <td>
                  <button className="btn btn-sm btn-outline">Edit</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="role-separation">
        <h3>Role Separation</h3>
        <div className="role-columns">
          <div className="role-column administrator">
            <h4>Administrator</h4>
            <ul>
              <li>Manages institution</li>
              <li>Manages users</li>
              <li>Manages courses and classes</li>
              <li>Manages payments</li>
              <li>Monitors performance</li>
              <li>Sends institutional communications</li>
              <li>Controls LMS settings</li>
            </ul>
          </div>
          <div className="role-column instructor">
            <h4>Instructor</h4>
            <ul>
              <li>Manages teaching</li>
              <li>Uploads learning materials</li>
              <li>Creates assignments</li>
              <li>Conducts assessments</li>
              <li>Marks assessments</li>
              <li>Communicates with students</li>
              <li>Tracks student progress</li>
            </ul>
          </div>
          <div className="role-column parent">
            <h4>Parent</h4>
            <ul>
              <li>Monitors child</li>
              <li>Views results</li>
              <li>Views attendance</li>
              <li>Views fee statements</li>
              <li>Receives notifications</li>
              <li>Communicates with school</li>
            </ul>
          </div>
        </div>
      </div>
    </div>
  );
}
