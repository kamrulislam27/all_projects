//! Invoice generation and billing management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Invoice status tracking
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvoiceStatus {
    /// Invoice created but not yet sent to customer
    Draft,
    /// Invoice sent to customer awaiting payment
    Sent,
    /// Customer has paid the invoice
    Paid,
    /// Payment failed after retries
    PaymentFailed,
    /// Invoice was cancelled
    Cancelled,
    /// Invoice was refunded
    Refunded,
}

impl std::fmt::Display for InvoiceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvoiceStatus::Draft => write!(f, "draft"),
            InvoiceStatus::Sent => write!(f, "sent"),
            InvoiceStatus::Paid => write!(f, "paid"),
            InvoiceStatus::PaymentFailed => write!(f, "payment_failed"),
            InvoiceStatus::Cancelled => write!(f, "cancelled"),
            InvoiceStatus::Refunded => write!(f, "refunded"),
        }
    }
}

/// Complete invoice data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: Uuid,
    pub subscription_id: Uuid,
    pub workspace_id: Uuid,
    pub customer_email: String,
    pub status: InvoiceStatus,
    /// Invoice line items (services/products)
    pub line_items: Vec<InvoiceLineItem>,
    /// Subtotal before tax/adjustments
    pub subtotal_usd: f64,
    /// Tax amount
    pub tax_amount_usd: f64,
    /// Tax rate applied as percentage
    pub tax_rate_percent: f32,
    /// Discounts applied (negative value)
    pub discount_usd: f64,
    /// Final total amount
    pub total_usd: f64,
    /// Currency code
    pub currency: String,
    /// Invoice period dates
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    /// Due date for payment
    pub due_date: DateTime<Utc>,
    /// When invoice was created
    pub created_at: DateTime<Utc>,
    /// When invoice was last updated
    pub updated_at: DateTime<Utc>,
    /// When payment was received (if paid)
    pub paid_at: Option<DateTime<Utc>>,
}

impl Invoice {
    /// Create new draft invoice
    pub fn new_draft(
        id: Uuid,
        subscription_id: Uuid,
        workspace_id: Uuid,
        customer_email: String,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
        due_date: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            subscription_id,
            workspace_id,
            customer_email,
            status: InvoiceStatus::Draft,
            line_items: vec![],
            subtotal_usd: 0.0,
            tax_amount_usd: 0.0,
            tax_rate_percent: 0.0,
            discount_usd: 0.0,
            total_usd: 0.0,
            currency: "usd".to_string(),
            period_start,
            period_end,
            due_date,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            paid_at: None,
        }
    }

    /// Add line item to invoice
    pub fn add_line_item(&mut self, item: InvoiceLineItem) {
        self.line_items.push(item);
        self.recalculate_totals();
    }

    /// Recalculate totals after adding items/discounts
    pub fn recalculate_totals(&mut self) {
        let subtotal: f64 = self.line_items.iter().map(|i| i.amount_usd).sum();
        let tax_amount = subtotal * (self.tax_rate_percent as f64 / 100.0);
        let total = subtotal + tax_amount - self.discount_usd;

        self.subtotal_usd = subtotal;
        self.tax_amount_usd = tax_amount;
        self.total_usd = total.max(0.0); // Ensure non-negative
    }

    /// Mark invoice as sent to customer
    pub fn mark_sent(&mut self) {
        if matches!(self.status, InvoiceStatus::Draft) {
            self.status = InvoiceStatus::Sent;
        }
        self.updated_at = Utc::now();
    }

    /// Mark invoice as paid
    pub fn mark_paid(&mut self) {
        if !matches!(self.status, InvoiceStatus::Paid | InvoiceStatus::Refunded) {
            self.status = InvoiceStatus::Paid;
            self.paid_at = Some(Utc::now());
        }
        self.updated_at = Utc::now();
    }

    /// Mark invoice as payment failed
    pub fn mark_payment_failed(&mut self, reason: Option<String>) {
        if !matches!(self.status, InvoiceStatus::Paid | InvoiceStatus::Refunded) {
            self.status = InvoiceStatus::PaymentFailed;
            // Store failure reason in metadata if we had that field
            let _ = reason;
        }
        self.updated_at = Utc::now();
    }

    /// Calculate days until due date
    pub fn days_until_due(&self) -> i64 {
        let now = Utc::now();
        if self.due_date > now {
            self.due_date.signed_duration_since(now).num_days()
        } else {
            -1 // Overdue
        }
    }

    /// Is this invoice overdue?
    pub fn is_overdue(&self) -> bool {
        Utc::now() > self.due_date && !matches!(self.status, InvoiceStatus::Paid | InvoiceStatus::Refunded)
    }

    /// Get formatted invoice number for display
    pub fn formatted_number(&self) -> String {
        let seq = self.id.to_string()[..8].to_string(); // Use first 8 chars of UUID as sequence
        format!("INV-{}", seq)
    }

    /// Calculate days since period start
    pub fn days_in_period(&self) -> i64 {
        self.period_end.signed_duration_since(self.period_start).num_days()
    }
}

/// Individual line item on an invoice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceLineItem {
    pub id: Uuid,
    /// Service/product description
    pub description: String,
    /// Product/service ID (for catalog lookup)
    pub product_id: Option<String>,
    /// Quantity
    pub quantity: i64,
    /// Unit price per unit
    pub unit_price_usd: f64,
    /// Final line item total (quantity * unit_price)
    pub amount_usd: f64,
}

impl InvoiceLineItem {
    /// Create new line item
    pub fn new(description: String, quantity: i64, unit_price_usd: f64) -> Self {
        let amount = (quantity as f64) * unit_price_usd;

        Self {
            id: Uuid::new_v4(),
            description,
            product_id: None,
            quantity,
            unit_price_usd,
            amount_usd: amount.max(0.0), // Ensure non-negative
        }
    }

    /// Set product ID (link to catalog)
    pub fn with_product(mut self, product_id: String) -> Self {
        self.product_id = Some(product_id);
        self
    }

    /// Calculate amount based on quantity and unit price
    pub fn recalculate_amount(&mut self) {
        self.amount_usd = ((self.quantity as f64) * self.unit_price_usd).max(0.0);
    }
}

/// Billing summary for a workspace/subscription
#[derive(Debug, Clone)]
pub struct BillingSummary {
    pub subscription_id: Uuid,
    pub workspace_id: Uuid,
    pub current_tier: String,
    /// Total spent this year so far
    pub yearly_spending_usd: f64,
    /// Average monthly spend (based on year)
    pub average_monthly_usd: f64,
    /// Number of unpaid invoices
    pub outstanding_invoices: u32,
    /// Total outstanding amount
    pub outstanding_amount_usd: f64,
    /// Payment method on file?
    pub has_payment_method: bool,
}

impl BillingSummary {
    /// Format currency amount with symbol
    pub fn format_currency(&self, amount: f64) -> String {
        format!("${:.2}", amount)
    }

    /// Get summary display string
    pub fn to_display_string(&self) -> String {
        format!(
            "Tier: {}, Yearly spent: {}, Avg monthly: {}, Outstanding: {}",
            self.current_tier,
            self.format_currency(self.yearly_spending_usd),
            self.format_currency(self.average_monthly_usd),
            if self.outstanding_amount_usd > 0.0 {
                self.format_currency(self.outstanding_amount_usd)
            } else {
                "None".to_string()
            }
        )
    }
}

/// Invoice statistics for dashboard
#[derive(Debug, Clone)]
pub struct InvoiceStats {
    pub total_invoices: i64,
    pub paid_this_month: i32,
    pub outstanding_count: i32,
    pub overdue_amount_usd: f64,
    pub total_revenue_usd: f64,
}

impl From<(i64, i32, i32, f64, f64)> for InvoiceStats {
    fn from((total, paid_this_month, outstanding, overdue_amount, revenue): (i64, i32, i32, f64, f64)) -> Self {
        Self {
            total_invoices: total,
            paid_this_month,
            outstanding_count: outstanding,
            overdue_amount_usd: overdue_amount,
            total_revenue_usd: revenue,
        }
    }
}

/// Database row for invoice query
#[derive(FromRow, Debug, Clone)]
pub struct InvoiceRow {
    pub id: Uuid,
    pub subscription_id: Uuid,
    pub workspace_id: Uuid,
    pub customer_email: String,
    pub status: String,
    pub subtotal_usd: f64,
    pub tax_amount_usd: f64,
    pub discount_usd: f64,
    pub total_usd: f64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub due_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub paid_at: Option<DateTime<Utc>>,
}

impl From<InvoiceRow> for Invoice {
    fn from(row: InvoiceRow) -> Self {
        let status = match row.status.as_str() {
            "draft" => InvoiceStatus::Draft,
            "sent" => InvoiceStatus::Sent,
            "paid" => InvoiceStatus::Paid,
            "payment_failed" => InvoiceStatus::PaymentFailed,
            "cancelled" => InvoiceStatus::Cancelled,
            "refunded" => InvoiceStatus::Refunded,
            _ => InvoiceStatus::Draft,
        };

        Self {
            id: row.id,
            subscription_id: row.subscription_id,
            workspace_id: row.workspace_id,
            customer_email: row.customer_email,
            status,
            line_items: vec![], // Would need separate query for items
            subtotal_usd: row.subtotal_usd,
            tax_amount_usd: row.tax_amount_usd,
            tax_rate_percent: 0.0,
            discount_usd: row.discount_usd,
            total_usd: row.total_usd,
            currency: "usd".to_string(),
            period_start: row.period_start,
            period_end: row.period_end,
            due_date: row.due_date,
            created_at: row.created_at,
            updated_at: row.created_at,
            paid_at: row.paid_at,
        }
    }
}
