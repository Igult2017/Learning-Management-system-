"use client";

import { useEffect, useState } from "react";
import { useParams, useRouter, useSearchParams } from "next/navigation";
import { getStudentApplicationStatus, studentVerifyPayment, StudentApplicationStatus } from "@/lib/api";

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    Submitted: "badge-secondary",
    UnderReview: "badge-info",
    Approved: "badge-success",
    Rejected: "badge-error",
    PaymentPending: "badge-warning",
    PaymentFailed: "badge-error",
    Enrolled: "badge-success",
  };
  return (
    <span className={`status-badge ${colors[status] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function StudentPaymentPage() {
  const params = useParams();
  const router = useRouter();
  const searchParams = useSearchParams();
  const applicationId = params.applicationId as string;
  
  const [application, setApplication] = useState<StudentApplicationStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [paymentProcessing, setPaymentProcessing] = useState(false);
  const [paymentSuccess, setPaymentSuccess] = useState(false);
  const [paymentMethod, setPaymentMethod] = useState<"card" | "bank" | "cash">("card");
  const [paymentReference, setPaymentReference] = useState("");

  useEffect(() => {
    loadApplication();
  }, [applicationId]);

  const loadApplication = async () => {
    try {
      const res = await getStudentApplicationStatus(applicationId);
      if (res.data) {
        setApplication(res.data);
      } else {
        setError("Application not found");
      }
    } catch (err: any) {
      setError(err.message || "Failed to load application");
    } finally {
      setLoading(false);
    }
  };

  const handlePayment = async () => {
    if (!application) return;
    
    setPaymentProcessing(true);
    setError(null);

    try {
      // Simulate payment gateway integration
      // In production, this would redirect to payment gateway
      const mockPaymentReference = `PAY_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
      
      // For demo, simulate successful payment
      const res = await studentVerifyPayment({
        application_id: application.id,
        payment_reference: mockPaymentReference,
        payment_status: "verified",
        payment_gateway: paymentMethod,
        amount: application.enrollment_type === "Paid" ? 10000 : 0, // $100 in cents
      });

      if (res.data.status === "Approved") {
        setPaymentSuccess(true);
        setPaymentReference(mockPaymentReference);
        
        // Redirect to password set page after short delay
        setTimeout(() => {
          router.push(`/student/set-password?username=${encodeURIComponent(res.data.username || "student")}&ref=${mockPaymentReference}`);
        }, 2000);
      } else {
        setError("Payment verification failed");
      }
    } catch (err: any) {
      setError(err.message || "Payment failed");
    } finally {
      setPaymentProcessing(false);
    }
  };

  if (loading) {
    return (
      <div className="student-payment-page">
        <div className="page-header">
          <h1>Course Payment</h1>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="student-payment-page">
        <div className="page-header">
          <h1>Course Payment</h1>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  if (!application) {
    return (
      <div className="student-payment-page">
        <div className="page-header">
          <h1>Course Payment</h1>
        </div>
        <div className="empty-state">Application not found</div>
      </div>
    );
  }

  if (paymentSuccess) {
    return (
      <div className="student-payment-page">
        <div className="page-header">
          <h1>Payment Successful!</h1>
          <p>Your payment has been verified. Redirecting to set your password...</p>
        </div>
        <div className="success-state">
          <div className="success-icon">✓</div>
          <h2>Payment Verified</h2>
          <p>Reference: {paymentReference}</p>
          <p>Your course access is being prepared. You'll be redirected to set your password.</p>
        </div>
      </div>
    );
  }

  return (
    <div className="student-payment-page">
      <div className="page-header">
        <h1>Course Payment</h1>
        <p>Complete your payment to access {application.course_name}</p>
      </div>

      {application.enrollment_type === "Free" && (
        <div className="alert alert-success">
          <strong>Free Course!</strong> This course is free. You should already have access. 
          <a href="/student/dashboard" className="btn btn-primary">Go to Dashboard</a>
        </div>
      )}

      {application.enrollment_type === "Paid" && application.status === "PaymentPending" && (
        <>
          <div className="application-summary">
            <div className="summary-card">
              <h3>{application.course_name}</h3>
              <p className="course-code">{application.course_id}</p>
              <StatusBadge status={application.status} />
            </div>
            <div className="summary-card payment-amount">
              <span className="amount-label">Amount Due</span>
              <span className="amount-value">${(10000 / 100).toFixed(2)}</span>
            </div>
          </div>

          <div className="payment-section">
            <h2>Choose Payment Method</h2>
            <div className="payment-methods">
              <label className={`payment-method ${paymentMethod === "card" ? "selected" : ""}`}>
                <input
                  type="radio"
                  name="payment_method"
                  value="card"
                  checked={paymentMethod === "card"}
                  onChange={() => setPaymentMethod("card")}
                />
                <div className="method-icon">💳</div>
                <div className="method-info">
                  <strong>Credit/Debit Card</strong>
                  <span>Visa, Mastercard, Amex</span>
                </div>
              </label>
              <label className={`payment-method ${paymentMethod === "bank" ? "selected" : ""}`}>
                <input
                  type="radio"
                  name="payment_method"
                  value="bank"
                  checked={paymentMethod === "bank"}
                  onChange={() => setPaymentMethod("bank")}
                />
                <div className="method-icon">🏦</div>
                <div className="method-info">
                  <strong>Bank Transfer</strong>
                  <span>Direct bank transfer</span>
                </div>
              </label>
              <label className={`payment-method ${paymentMethod === "cash" ? "selected" : ""}`}>
                <input
                  type="radio"
                  name="payment_method"
                  value="cash"
                  checked={paymentMethod === "cash"}
                  onChange={() => setPaymentMethod("cash")}
                />
                <div className="method-icon">💵</div>
                <div className="method-info">
                  <strong>Cash Payment</strong>
                  <span>Pay at admin office</span>
                </div>
              </label>
            </div>

            {paymentMethod === "cash" && (
              <div className="cash-instructions">
                <h3>Cash Payment Instructions</h3>
                <ol>
                  <li>Visit the college finance office during business hours</li>
                  <li>Provide this application ID: <code>{application.id}</code></li>
                  <li>Pay the amount of <strong>${(10000 / 100).toFixed(2)}</strong></li>
                  <li>Admin will verify payment and grant you access</li>
                </ol>
                <p className="note">Your access will be activated once admin verifies your cash payment.</p>
              </div>
            )}

            {paymentMethod !== "cash" && (
              <button 
                className="btn btn-primary btn-large btn-full" 
                onClick={handlePayment}
                disabled={paymentProcessing}
              >
                {paymentProcessing ? "Processing..." : `Pay $${(10000 / 100).toFixed(2)}`}
              </button>
            )}

            <div className="payment-note">
              <p>By proceeding, you agree to the course terms and refund policy.</p>
              <p>Payment deadline: {application.payment_deadline ? new Date(application.payment_deadline).toLocaleDateString() : "7 days from approval"}</p>
            </div>
          </div>
        </>
      )}

      {application.enrollment_type === "Paid" && application.status === "Approved" && !paymentSuccess && (
        <div className="alert alert-success">
          <strong>Payment Verified!</strong> Your payment has been confirmed. 
          <a href={`/student/set-password?username=student&ref=${application.payment_reference}`} className="btn btn-primary">
            Set Your Password
          </a>
        </div>
      )}

      {application.status === "Rejected" && (
        <div className="alert alert-error">
          <strong>Application Rejected</strong>
          {application.rejection_reason && <p>Reason: {application.rejection_reason}</p>}
        </div>
      )}
    </div>
  );
}