import { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "About Us | College LMS",
  description: "Learn about our college's mission, values, history, and leadership.",
};

export default function AboutPage() {
  return (
    <div className="about-page">
      <section className="page-hero">
        <div className="container">
          <h1>About Us</h1>
          <p>Empowering education through innovation and excellence</p>
        </div>
      </section>

      <section className="about-mission">
        <div className="container">
          <div className="mission-grid">
            <div className="mission-card">
              <div className="mission-icon">🎯</div>
              <h2>Our Mission</h2>
              <p>To provide accessible, high-quality education that empowers students to achieve their academic and professional goals through innovative learning technologies and dedicated faculty support.</p>
            </div>
            <div className="mission-card">
              <div className="mission-icon">👁️</div>
              <h2>Our Vision</h2>
              <p>To be a leading global institution recognized for academic excellence, research innovation, and producing graduates who make meaningful contributions to society.</p>
            </div>
            <div className="mission-card">
              <div className="mission-icon">💎</div>
              <h2>Our Values</h2>
              <ul>
                <li><strong>Excellence</strong> - Striving for the highest standards</li>
                <li><strong>Integrity</strong> - Honest and ethical in all we do</li>
                <li><strong>Innovation</strong> - Embracing new ideas and technologies</li>
                <li><strong>Inclusivity</strong> - Welcoming diverse perspectives</li>
                <li><strong>Student-Centered</strong> - Putting learners first</li>
              </ul>
            </div>
          </div>
        </div>
      </section>

      <section className="about-story">
        <div className="container">
          <div className="story-content">
            <h2>Our Story</h2>
            <p>Founded with a vision to transform higher education, our college has grown from a small institution to a comprehensive learning community serving thousands of students worldwide.</p>
            <p>Through our Learning Management System, we bridge the gap between traditional classroom education and modern digital learning, providing flexibility without compromising quality.</p>
            <p>Our faculty comprises industry experts and academic leaders who bring real-world experience into the virtual classroom, ensuring our curriculum remains relevant and practical.</p>
          </div>
        </div>
      </section>

      <section className="about-stats">
        <div className="container">
          <div className="stats-grid">
            <div className="stat-item">
              <span className="stat-number">10,000+</span>
              <span className="stat-label">Students Enrolled</span>
            </div>
            <div className="stat-item">
              <span className="stat-number">500+</span>
              <span className="stat-label">Courses Offered</span>
            </div>
            <div className="stat-item">
              <span className="stat-number">200+</span>
              <span className="stat-label">Expert Faculty</span>
            </div>
            <div className="stat-item">
              <span className="stat-number">95%</span>
              <span className="stat-label">Graduation Rate</span>
            </div>
          </div>
        </div>
      </section>

      <section className="about-leadership">
        <div className="container">
          <h2>Leadership Team</h2>
          <div className="leadership-grid">
            <div className="leader-card">
              <div className="leader-avatar">👨‍💼</div>
              <h3>Dr. Robert Johnson</h3>
              <p className="leader-title">College Principal</p>
              <p className="leader-bio">20+ years in higher education leadership</p>
            </div>
            <div className="leader-card">
              <div className="leader-avatar">👩‍💼</div>
              <h3>Prof. Maria Santos</h3>
              <p className="leader-title">Vice Principal, Academics</p>
              <p className="leader-bio">PhD in Educational Technology</p>
            </div>
            <div className="leader-card">
              <div className="leader-avatar">👨‍💼</div>
              <h3>Dr. James Wilson</h3>
              <p className="leader-title">Dean of Students</p>
              <p className="leader-bio">Student affairs & support specialist</p>
            </div>
            <div className="leader-card">
              <div className="leader-avatar">👩‍💼</div>
              <h3>Prof. Lisa Chen</h3>
              <p className="leader-title">Dean of Faculty</p>
              <p className="leader-bio">Curriculum innovation champion</p>
            </div>
          </div>
        </div>
      </section>

      <section className="about-cta">
        <div className="container">
          <h2>Ready to Start Your Journey?</h2>
          <p>Join thousands of students who have transformed their careers through our programs.</p>
          <div className="cta-buttons">
            <Link href="/courses" className="btn btn-primary btn-large">Explore Courses</Link>
            <Link href="/auth/signup" className="btn btn-secondary btn-large">Apply Now</Link>
          </div>
        </div>
      </section>
    </div>
  );
}