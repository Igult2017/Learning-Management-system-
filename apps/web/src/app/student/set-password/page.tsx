"use client";

import { useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { studentSetPassword } from "@/lib/api";

export default function StudentSetPasswordPage() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const username = searchParams.get("username") || "";
  const paymentRef = searchParams.get("ref") || "";
  
  const [temporaryPassword, setTemporaryPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [showPassword, setShowPassword] = useState(false);

  const validatePassword = (password: string): string | null => {
    if (password.length < 8) return "Password must be at least 8 characters";
    if (!/[A-Z]/.test(password)) return "Password must contain at least one uppercase letter";
    if (!/[a-z]/.test(password)) return "Password must contain at least one lowercase letter";
    if (!/[0-9]/.test(password)) return "Password must contain at least one number";
    if (!/[!@#$%^&*]/.test(password)) return "Password must contain at least one special character (!@#$%^&*)";
    return null;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSuccess(null);

    const validationError = validatePassword(newPassword);
    if (validationError) {
      setError(validationError);
      return;
    }

    if (newPassword !== confirmPassword) {
      setError("Passwords do not match");
      return;
    }

    if (!temporaryPassword.trim()) {
      setError("Please enter the temporary password sent to you");
      return;
    }

    setLoading(true);

    try {
      const res = await studentSetPassword({
        student_id: "", // Would come from auth context
        username,
        temporary_password: temporaryPassword,
        new_password: newPassword,
      });

      setSuccess(res.data);
      
      // Redirect to login after success
      setTimeout(() => {
        router.push("/auth/login?password_set=true");
      }, 2000);
    } catch (err: any) {
      setError(err.message || "Failed to set password");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="auth-page student-set-password-page">
      <div className="auth-container">
        <div className="auth-card">
          <div className="auth-header">
            <div className="auth-logo">
              <span className="logo-icon">🔐</span>
              <span className="logo-text">Set Password</span>
            </div>
            <h1>Create Your Password</h1>
            <p>Your account has been created. Set a secure password to access your courses.</p>
          </div>

          {username && (
            <div className="username-display">
              <label>Username:</label>
              <code>{username}</code>
            </div>
          )}

          {paymentRef && (
            <div className="payment-ref-display">
              <label>Payment Reference:</label>
              <code>{paymentRef}</code>
            </div>
          )}

          {error && <div className="alert alert-error">{error}</div>}
          {success && <div className="alert alert-success">{success}</div>}

          <form onSubmit={handleSubmit} className="auth-form">
            <div className="form-group">
              <label htmlFor="temp_password">Temporary Password</label>
              <div className="password-input-wrapper">
                <input
                  id="temp_password"
                  type={showPassword ? "text" : "password"}
                  value={temporaryPassword}
                  onChange={(e) => setTemporaryPassword(e.target.value)}
                  placeholder="Enter temporary password from email/WhatsApp"
                  required
                  autoComplete="current-password"
                  disabled={loading}
                />
                <button
                  type="button"
                  className="password-toggle"
                  onClick={() => setShowPassword(!showPassword)}
                  aria-label={showPassword ? "Hide password" : "Show password"}
                >
                  {showPassword ? "👁️" : "🔒"}
                </button>
              </div>
              <small className="form-hint">This is the password sent to you via email or WhatsApp after payment</small>
            </div>

            <div className="form-group">
              <label htmlFor="new_password">New Password</label>
              <div className="password-input-wrapper">
                <input
                  id="new_password"
                  type={showPassword ? "text" : "password"}
                  value={newPassword}
                  onChange={(e) => setNewPassword(e.target.value)}
                  placeholder="Create a strong password"
                  required
                  autoComplete="new-password"
                  disabled={loading}
                />
                <button
                  type="button"
                  className="password-toggle"
                  onClick={() => setShowPassword(!showPassword)}
                  aria-label={showPassword ? "Hide password" : "Show password"}
                >
                  {showPassword ? "👁️" : "🔒"}
                </button>
              </div>
              <div className="password-requirements">
                <span>{newPassword.length >= 8 ? "✓" : "✗"} At least 8 characters</span>
                <span>{/[A-Z]/.test(newPassword) ? "✓" : "✗"} One uppercase letter</span>
                <span>{/[a-z]/.test(newPassword) ? "✓" : "✗"} One lowercase letter</span>
                <span>{/[0-9]/.test(newPassword) ? "✓" : "✗"} One number</span>
                <span>{/[!@#$%^&*]/.test(newPassword) ? "✓" : "✗"} One special character</span>
              </div>
            </div>

            <div className="form-group">
              <label htmlFor="confirm_password">Confirm New Password</label>
              <input
                id="confirm_password"
                type={showPassword ? "text" : "password"}
                value={confirmPassword}
                onChange={(e) => setConfirmPassword(e.target.value)}
                placeholder="Confirm your new password"
                required
                autoComplete="new-password"
                disabled={loading}
              />
            </div>

            <button type="submit" className="btn btn-primary btn-full" disabled={loading}>
              {loading ? "Setting Password..." : "Set Password & Continue"}
            </button>
          </form>

          <div className="auth-footer">
            <p>Already have a password? <a href="/auth/login">Sign in</a></p>
          </div>
        </div>
      </div>
    </div>
  );
}