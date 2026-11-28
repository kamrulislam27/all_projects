//! Error types for billing operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BillingError {
    #[error("Subscription not found: {0}")]
    SubscriptionNotFound(String),

    #[error("Invalid subscription status transition: {from} -> {to}")]
    InvalidStatusTransition { from: String, to: String },

    #[error("Payment failed: {0}")]
    PaymentFailed(String),

    #[error("Insufficient funds for purchase")]
    InsufficientFunds,

    #[error("Invalid price: {0}")]
    InvalidPrice(String),

    #[error("Usage exceeded quota: {metric}, used={used}, quota={quota}")]
    QuotaExceeded { metric: String, used: u64, quota: u64 },

    #[error("Proration not supported for this plan change")]
    ProrationNotSupported,

    #[error("Refund already processed for invoice: {0}")]
    RefundAlreadyProcessed(String),

    #[error("Invoice not found: {0}")]
    InvoiceNotFound(String),

    #[error("Invoice already paid: {0}")]
    InvoiceAlreadyPaid(String),

    #[error("Invalid currency: {0}")]
    InvalidCurrency(String),

    #[error("Tax calculation error: {0}")]
    TaxCalculationFailed(String),

    #[error("Billing address required for this purchase")]
    BillingAddressRequired,

    #[error("Payment method required")]
    PaymentMethodRequired,

    #[error("Invalid payment method ID: {0}")]
    InvalidPaymentMethod(String),

    #[error("Retry limit exceeded: subscription paused")]
    RetryLimitExceeded,

    #[error("Upgrade not available for this user type")]
    UpgradeNotAllowed,

    #[error("Downgrade scheduled but pending")]
    DowngradePending,

    #[error("Billing interval mismatch: expected={expected}, got={got}")]
    IntervalMismatch { expected: String, got: String },

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for BillingError {
    fn from(err: sqlx::Error) -> Self {
        BillingError::Internal(format!("Database error: {}", err))
    }
}
