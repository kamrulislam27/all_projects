//! Pricing configuration and plan management.

use serde::{Deserialize, Serialize};

/// Base price point for a subscription tier
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricePoint {
    /// Price in smallest currency unit (cents)
    pub amount: i64,
    /// Currency code (ISO 4217)
    pub currency: String,
    /// Unit for the price (monthly, yearly, per GB, etc.)
    pub unit: PriceUnit,
}

impl PricePoint {
    /// Create new price point
    pub fn new(amount_cents: i64, currency: &str) -> Self {
        Self {
            amount: amount_cents * 100, // Store in cents/smallest unit
            currency: currency.to_lowercase(),
            unit: PriceUnit::Monthly,
        }
    }

    /// Get price as floating point dollars/euros/etc.
    pub fn as_amount(&self) -> f64 {
        self.amount as f64 / 100.0
    }

    /// Format price with currency symbol
    pub fn format_price(&self) -> String {
        let amount = self.as_amount();
        let symbol = match self.currency.as_str() {
            "usd" => "$",
            "eur" => "€",
            "gbp" => "£",
            "jpy" => "¥",
            _ => "",
        };

        format!("{}{:.2}", symbol, amount)
    }

    /// Get display unit (month/year/etc.)
    pub fn display_unit(&self) -> &'static str {
        match self.unit {
            PriceUnit::Monthly => "month",
            PriceUnit::Yearly => "year",
            PriceUnit::PerGB => "GB",
            PriceUnit::PerUser => "user",
            _ => "",
        }
    }
}

/// Unit for pricing calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriceUnit {
    Monthly,
    Yearly,
    PerGB,
    PerUser,
    OneTime,
}

impl std::fmt::Display for PriceUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriceUnit::Monthly => write!(f, "monthly"),
            PriceUnit::Yearly => write!(f, "yearly"),
            PriceUnit::PerGB => write!(f, "per_gb"),
            PriceUnit::PerUser => write!(f, "per_user"),
            PriceUnit::OneTime => write!(f, "one_time"),
        }
    }
}

/// Complete pricing plan definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingPlan {
    pub id: String,         // e.g., "professional_monthly"
    pub name: String,       // Display name
    pub tier: crate::subscription::SubscriptionTier,
    pub price_point: PricePoint,
    /// Features included in this plan
    pub features: Vec<Feature>,
    /// Quotas/limits for this plan
    pub quotas: QuotaConfig,
    /// Is this the default plan for new users?
    pub is_default: bool,
    /// Billing cycle (monthly/yearly)
    pub billing_cycle: BillingCycle,
    /// Discount percentage for annual billing
    pub annual_discount_percent: u32,
}

impl PricingPlan {
    /// Create new pricing plan
    pub fn new(
        id: String,
        name: String,
        tier: crate::subscription::SubscriptionTier,
        monthly_cents: i64,
    ) -> Self {
        Self {
            id,
            name,
            tier,
            price_point: PricePoint::new(monthly_cents, "usd"),
            features: vec![],
            quotas: QuotaConfig::default(),
            is_default: false,
            billing_cycle: BillingCycle::Monthly,
            annual_discount_percent: 0,
        }
    }

    /// Add feature to plan
    pub fn with_feature(mut self, feature_name: String) -> Self {
        self.features.push(Feature { name: feature_name, included: true, description: None });
        self
    }

    /// Set quotas for this plan
    pub fn with_quotas(mut self, quotas: QuotaConfig) -> Self {
        self.quotas = quotas;
        self
    }

    /// Add yearly discount
    pub fn with_annual_discount(mut self, percent: u32) -> Self {
        self.annual_discount_percent = percent;
        self
    }

    /// Get annualized price (with discount applied)
    pub fn annual_price(&self) -> Option<i64> {
        if self.annual_discount_percent > 0 {
            let monthly = self.price_point.as_amount();
            let annual_before_discount = monthly * 12.0;
            let discount = annual_before_discount * (self.annual_discount_percent as f64 / 100.0);
            Some((annual_before_discount - discount).round() as i64)
        } else {
            None
        }
    }

    /// Get effective price per month (when paid annually)
    pub fn monthly_effective_price(&self) -> f64 {
        if let Some(annual) = self.annual_price() {
            annual as f64 / 12.0
        } else {
            self.price_point.as_amount()
        }
    }

    /// Calculate prorated charge for plan change mid-cycle
    pub fn calculate_proration(
        &self,
        old_plan: &PricingPlan,
        days_remaining: i32,
        is_upgrade: bool,
    ) -> Option<i64> {
        let daily_rate = self.price_point.as_amount() / 30.0;
        let old_daily = old_plan.price_point.as_amount() / 30.0;

        let difference = if is_upgrade {
            daily_rate - old_daily
        } else {
            old_daily - daily_rate
        };

        Some((difference * (days_remaining as f64) / 30.0).round() as i64)
    }

    /// Get feature check result
    pub fn has_feature(&self, feature_name: &str) -> bool {
        self.features.iter().any(|f| f.name == feature_name && f.included)
    }
}

/// Feature included in a plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub name: String,
    /// Whether this feature is included or requires add-on purchase
    pub included: bool,
    pub description: Option<String>,
}

/// Quota configuration for plan limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaConfig {
    /// Maximum storage in GB
    pub max_storage_gb: u64,
    /// Max number of team members/users
    pub max_users: u32,
    /// API calls per day
    pub api_calls_per_day: u64,
    /// Transfers per month
    pub transfers_per_month: i32,
    /// Number of backup schedules allowed
    pub backup_schedules: u32,
}

impl Default for QuotaConfig {
    fn default() -> Self {
        Self {
            max_storage_gb: 0, // Unlimited
            max_users: 1,       // Single user
            api_calls_per_day: 10_000,
            transfers_per_month: 100,
            backup_schedules: 3,
        }
    }
}

/// Billing cycle types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillingCycle {
    Monthly,
    Yearly,
}

impl std::fmt::Display for BillingCycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BillingCycle::Monthly => write!(f, "monthly"),
            BillingCycle::Yearly => write!(f, "yearly"),
        }
    }
}

/// Complete pricing configuration with all plans
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingConfig {
    /// All available pricing plans
    pub plans: Vec<PricingPlan>,
    /// Free tier plan
    pub free_tier: PricingPlan,
    /// Default currency for new subscriptions
    pub default_currency: String,
    /// Supported currencies
    pub supported_currencies: Vec<String>,
}

impl PricingConfig {
    /// Create configuration with standard plans
    pub fn with_standard_plans() -> Self {
        let free = PricingPlan::new(
            "free".to_string(),
            "Free".to_string(),
            crate::subscription::SubscriptionTier::Free,
            0, // Free tier has no price
        )
        .with_feature("personal_storage".to_string())
        .with_feature("1_device".to_string());

        let professional = PricingPlan::new(
            "professional_monthly".to_string(),
            "Professional".to_string(),
            crate::subscription::SubscriptionTier::Professional,
            999, // $9.99/month in cents
        )
        .with_feature("unlimited_storage".to_string())
        .with_feature("up_to_5_users".to_string())
        .with_feature("priority_support".to_string())
        .with_annual_discount(20)
        .with_quotas(QuotaConfig {
            max_storage_gb: 1000, // 1TB
            max_users: 5,
            api_calls_per_day: 100_000,
            transfers_per_month: 1000,
            backup_schedules: 10,
        });

        let business = PricingPlan::new(
            "business_monthly".to_string(),
            "Business".to_string(),
            crate::subscription::SubscriptionTier::Business,
            2999, // $29.99/month in cents
        )
        .with_feature("unlimited_users".to_string())
        .with_feature("advanced_analytics".to_string())
        .with_feature("dedicated_support".to_string())
        .with_annual_discount(25)
        .with_quotas(QuotaConfig {
            max_storage_gb: 10000, // 10TB
            max_users: 100,
            api_calls_per_day: 1_000_000,
            transfers_per_month: 10000,
            backup_schedules: 50,
        });

        Self {
            plans: vec![professional, business],
            free_tier: free,
            default_currency: "usd".to_string(),
            supported_currencies: vec!["usd".to_string(), "eur".to_string(), "gbp".to_string()],
        }
    }

    /// Get plan by tier (monthly price)
    pub fn get_plan_for_tier(&self, tier: &crate::subscription::SubscriptionTier) -> Option<&PricingPlan> {
        self.plans.iter().find(|p| &p.tier == tier)
            .or_else(|| {
                if *tier == crate::subscription::SubscriptionTier::Free {
                    Some(&self.free_tier)
                } else {
                    None
                }
            })
    }

    /// Get plan ID for a tier
    pub fn get_plan_id_for_tier(&self, tier: &crate::subscription::SubscriptionTier) -> String {
        self.get_plan_for_tier(tier)
            .map(|p| p.id.clone())
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// Calculate prorated amount for mid-cycle change
    pub fn calculate_proration(
        &self,
        old_tier: &crate::subscription::SubscriptionTier,
        new_tier: &crate::subscription::SubscriptionTier,
        days_remaining: i32,
        is_upgrade: bool,
    ) -> Option<i64> {
        let old_plan = self.get_plan_for_tier(old_tier)?;
        let new_plan = self.get_plan_for_tier(new_tier)?;

        new_plan.calculate_proration(old_plan, days_remaining, is_upgrade)
    }
}

impl Default for PricingConfig {
    fn default() -> Self {
        Self::with_standard_plans()
    }
}
