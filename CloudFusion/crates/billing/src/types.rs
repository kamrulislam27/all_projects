//! Shared billing types.

use serde::{Deserialize, Serialize};

pub use crate::usage::UsageMetric;

/// Supported billing currencies (ISO 4217 codes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Inr,
    Other(String),
}

impl Currency {
    /// ISO 4217 code for this currency.
    pub fn code(&self) -> &str {
        match self {
            Currency::Usd => "usd",
            Currency::Eur => "eur",
            Currency::Gbp => "gbp",
            Currency::Inr => "inr",
            Currency::Other(code) => code,
        }
    }

    /// Symbol used for display formatting.
    pub fn symbol(&self) -> &str {
        match self {
            Currency::Usd => "$",
            Currency::Eur => "€",
            Currency::Gbp => "£",
            Currency::Inr => "₹",
            Currency::Other(_) => "",
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

/// Payment method types supported by the billing system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentMethod {
    /// Credit or debit card
    Card,
    /// PayPal account
    PayPal,
    /// Bank transfer / invoicing
    BankTransfer,
    /// Cryptocurrency payment
    Crypto,
}

impl std::fmt::Display for PaymentMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentMethod::Card => write!(f, "card"),
            PaymentMethod::PayPal => write!(f, "paypal"),
            PaymentMethod::BankTransfer => write!(f, "bank_transfer"),
            PaymentMethod::Crypto => write!(f, "crypto"),
        }
    }
}
