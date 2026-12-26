// Pesapal payment integration for the college LMS.
// Supports Pesapal V3 API: OAuth access token, order submission,
// transaction status, IPN registration, and webhook handling.

export interface PesapalConfig {
  consumer_key: string;
  consumer_secret: string;
  base_url: string; // "https://pay.pesapal.com/v3" or sandbox
  callback_url: string;
  notification_id?: string;
}

export interface PesapalTokenResponse {
  token: string;
  expiry_date: string;
}

export interface PesapalOrderRequest {
  id: string;
  currency: string;
  amount: number;
  description: string;
  callback_url: string;
  notification_id?: string;
  billing_address: {
    email_address: string;
    phone_number: string;
    country_code: string;
    first_name: string;
    last_name: string;
  };
  line_items: Array<{
    unique_id: string;
    sku: string;
    description: string;
    quantity: number;
    unit_price: number;
  }>;
}

export interface PesapalOrderResponse {
  order_tracking_id: string;
  order_merchant_reference: string;
  order_date: string;
  last_changed_date: string;
  redirect_url: string;
  cancellation_url: string;
  callback_url: string;
  notification_id: string;
  error?: {
    code: string;
    message: string;
  };
}

export interface PesapalTransactionStatus {
  order_tracking_id: string;
  merchant_reference: string;
  transaction_date: string;
  status: string;
  payment_method: string;
  account: string;
  amount: number;
  currency: string;
  description: string;
  callback_url: string;
  error?: {
    code: string;
    message: string;
  };
}

export interface InvoicePayment {
  invoice_id: string;
  student_id: string;
  student_name: string;
  course_id?: string;
  course_name?: string;
  amount: number;
  currency: string;
  status: 'pending' | 'paid' | 'failed' | 'refunded';
  payment_method?: string;
  transaction_id?: string;
  paid_at?: string;
  created_at: string;
}

export interface StudentAccountBalance {
  student_id: string;
  student_name: string;
  total_fees: number;
  total_paid: number;
  outstanding_balance: number;
  currency: string;
  invoices: InvoicePayment[];
}

/**
 * Pesapal OAuth access token
 */
async function getPesapalAccessToken(config: PesapalConfig): Promise<string> {
  const res = await fetch(`${config.base_url}/api/Auth/RequestToken`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept': 'application/json',
    },
    body: JSON.stringify({
      consumer_key: config.consumer_key,
      consumer_secret: config.consumer_secret,
    }),
  });

  if (!res.ok) {
    throw new Error(`Pesapal auth failed: ${res.status}`);
  }

  const data: PesapalTokenResponse = await res.json();
  return data.token;
}

/**
 * Submit order to Pesapal and get redirect URL
 */
export async function createPesapalOrder(
  config: PesapalConfig,
  order: PesapalOrderRequest,
): Promise<PesapalOrderResponse> {
  const token = await getPesapalAccessToken(config);

  const res = await fetch(`${config.base_url}/api/Transactions/SubmitOrderRequest`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept': 'application/json',
      'Authorization': `Bearer ${token}`,
    },
    body: JSON.stringify(order),
  });

  if (!res.ok) {
    const errorText = await res.text();
    throw new Error(`Pesapal order failed: ${res.status} ${errorText}`);
  }

  return res.json();
}

/**
 * Query transaction status from Pesapal
 */
export async function queryTransactionStatus(
  config: PesapalConfig,
  orderTrackingId: string,
): Promise<PesapalTransactionStatus> {
  const token = await getPesapalAccessToken(config);

  const res = await fetch(
    `${config.base_url}/api/Transactions/GetTransactionStatus?orderTrackingId=${orderTrackingId}`,
    {
      method: 'GET',
      headers: {
        'Accept': 'application/json',
        'Authorization': `Bearer ${token}`,
      },
    },
  );

  if (!res.ok) {
    throw new Error(`Pesapal status query failed: ${res.status}`);
  }

  return res.json();
}

/**
 * Register IPN URL for payment notifications
 */
export async function registerIPN(
  config: PesapalConfig,
  url: string,
): Promise<{ notification_id: string }> {
  const token = await getPesapalAccessToken(config);

  const res = await fetch(`${config.base_url}/api/URLSetup/RegisterIpn`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept': 'application/json',
      'Authorization': `Bearer ${token}`,
    },
    body: JSON.stringify({
      url,
      ipn_notification_type: 'POST',
    }),
  });

  if (!res.ok) {
    throw new Error(`Pesapal IPN registration failed: ${res.status}`);
  }

  return res.json();
}

/**
 * API functions for the LMS payment system
 */

export async function getStudentAccountBalance(
  studentId: string,
): Promise<StudentAccountBalance> {
  return apiFetch(`/students/${studentId}/account-balance`);
}

export async function listStudentInvoices(
  studentId: string,
): Promise<{ data: InvoicePayment[]; total: number }> {
  return apiFetch(`/students/${studentId}/invoices`);
}

export async function createInvoicePayment(
  invoiceId: string,
  data: {
    amount: number;
    currency: string;
    payment_method: 'pesapal' | 'bank_transfer' | 'cash' | 'check';
    student_id: string;
  },
): Promise<{ data: InvoicePayment }> {
  return apiFetch(`/admin/invoices/${invoiceId}/payments`, {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function createPesapalPayment(
  data: {
    invoice_id: string;
    student_email: string;
    student_phone: string;
    student_first_name: string;
    student_last_name: string;
    student_country: string;
    amount: number;
    currency: string;
    description: string;
    course_id?: string;
    course_name?: string;
  },
): Promise<{ order_tracking_id: string; redirect_url: string; merchant_reference: string }> {
  return apiFetch('/api/payments/pesapal/create-order', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function verifyPesapalPayment(
  orderTrackingId: string,
): Promise<PesapalTransactionStatus> {
  return apiFetch(`/api/payments/pesapal/verify?orderTrackingId=${orderTrackingId}`);
}

export async function listPayments(
  page = 1,
  perPage = 20,
): Promise<{ data: InvoicePayment[]; total: number }> {
  return apiFetch(`/admin/payments?page=${page}&per_page=${perPage}`);
}
