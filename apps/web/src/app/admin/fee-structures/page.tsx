"use client";

import { useEffect, useState } from "react";
import {
  listFeeStructures,
  createFeeStructure,
  FeeStructure,
  FeeStructureCreateData,
} from "@/lib/api";

export default function FeeStructuresPage() {
  const [structures, setStructures] = useState<FeeStructure[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<FeeStructureCreateData>({
    program_id: "",
    fee_type: "",
    amount: "0",
    currency: "USD",
    academic_year_id: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadFeeStructures();
  }, []);

  const loadFeeStructures = async () => {
    try {
      const res = await listFeeStructures(1, 50);
      setStructures(res.data);
    } catch (err: any) {
      console.error("Failed to load fee structures:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createFeeStructure({
        program_id: formData.program_id || undefined,
        fee_type: formData.fee_type,
        amount: parseFloat(formData.amount) || 0,
        currency: formData.currency,
        academic_year_id: formData.academic_year_id || undefined,
      });
      setSuccess("Fee structure created successfully!");
      setShowCreate(false);
      setFormData({
        program_id: "",
        fee_type: "",
        amount: "0",
        currency: "USD",
        academic_year_id: "",
      });
      loadFeeStructures();
    } catch (err: any) {
      setError(err.message || "Failed to create fee structure");
    }
  };

  const handleChange = (key: keyof FeeStructureCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading fee structures...</div>;

  return (
    <div className="admin-page fee-structures-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Fee Structures</h1>
          <p>Configure fee structures for different programs.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Add Fee Structure
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Add New Fee Structure</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Program ID</label>
                <input
                  type="text"
                  name="program_id"
                  value={formData.program_id}
                  onChange={(e) => handleChange("program_id", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Fee Type</label>
                <input
                  type="text"
                  name="fee_type"
                  value={formData.fee_type}
                  onChange={(e) => handleChange("fee_type", e.target.value)}
                  placeholder="e.g. Tuition, Registration, Lab"
                  required
                />
              </div>
              <div className="form-group">
                <label>Amount</label>
                <input
                  type="number"
                  name="amount"
                  value={formData.amount}
                  onChange={(e) => handleChange("amount", e.target.value)}
                  min="0"
                  step="0.01"
                  required
                />
              </div>
              <div className="form-group">
                <label>Currency</label>
                <select
                  name="currency"
                  value={formData.currency}
                  onChange={(e) => handleChange("currency", e.target.value)}
                >
                  <option value="USD">USD</option>
                  <option value="KES">KES</option>
                  <option value="NGN">NGN</option>
                  <option value="GHS">GHS</option>
                </select>
              </div>
              <div className="form-group">
                <label>Academic Year ID</label>
                <input
                  type="text"
                  name="academic_year_id"
                  value={formData.academic_year_id}
                  onChange={(e) =>
                    handleChange("academic_year_id", e.target.value)
                  }
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Add Fee Structure
              </button>
              <button
                type="button"
                className="btn btn-outline"
                onClick={() => setShowCreate(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Program ID</th>
              <th>Fee Type</th>
              <th>Amount</th>
              <th>Currency</th>
              <th>Academic Year</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {structures.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No fee structures found.
                </td>
              </tr>
            ) : (
              structures.map((fs) => (
                <tr key={fs.id}>
                  <td>{fs.program_id || "All Programs"}</td>
                  <td>{fs.fee_type}</td>
                  <td>${fs.amount.toLocaleString()}</td>
                  <td>{fs.currency}</td>
                  <td>{fs.academic_year_id || "N/A"}</td>
                  <td>
                    <button className="btn btn-sm btn-outline">Edit</button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
