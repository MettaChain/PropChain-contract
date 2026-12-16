#![allow(clippy::clone_on_copy)] // fires inside ink! generated storage code
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(unexpected_cfgs)]
#![allow(clippy::new_without_default)]

use ink::prelude::string::String;
use ink::prelude::vec::Vec;

/// Standalone staking-dashboard helper with its own events, error type and
/// unit tests (wired into the crate per Issue #983; previously a dead file
/// that was never compiled or tested).
pub mod staking_dashboard;

#[cfg(test)]
mod coverage_tests;

#[ink::contract]
pub mod propchain_analytics {
    use super::*;

    /// Market metrics representing aggregated property data.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct MarketMetrics {
        pub average_price: u128,
        pub total_volume: u128,
        pub properties_listed: u64,
    }

    /// Portfolio performance for an individual owner.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    #[allow(dead_code)]
    pub struct PortfolioPerformance {
        pub total_value: u128,
        pub property_count: u64,
        pub recent_transactions: u64,
    }

    /// A single position within an owner's real estate portfolio.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct PortfolioPosition {
        pub property_type: propchain_traits::PropertyType,
        pub value: u128,
    }

    /// Suggestion for portfolio rebalancing at the property type level.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct RebalancingSuggestion {
        pub property_type: propchain_traits::PropertyType,
        pub current_allocation_bips: u32,
        pub target_allocation_bips: u32,
        pub recommendation: String,
    }

    /// Trend analysis with historical data.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct MarketTrend {
        pub period_start: u64,
        pub period_end: u64,
        pub price_change_percentage: i32,
        pub volume_change_percentage: i32,
    }

    /// Maximum number of items allowed in a batch operation to stay within gas limits.
    const MAX_BATCH_SIZE: usize = 20;

    /// Data structure for a single metric update used in batch operations
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct MetricUpdate {
        pub average_price: u128,
        pub total_volume: u128,
        pub properties_listed: u64,
    }

    /// User behavior analytics for a specific account.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    #[allow(dead_code)]
    pub struct UserBehavior {
        pub account: AccountId,
        pub total_interactions: u64,
        pub preferred_property_type: String,
        pub risk_score: u8,
    }

    /// Crowd wisdom sentiment derived from prediction markets
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct MarketSentiment {
        pub bull_volume: u128,
        pub bear_volume: u128,
        pub bull_bear_ratio_bips: u32, // Ratio in basis points (10000 = 100%)
    }

    /// Market Report.
    #[derive(
        Debug, Clone, PartialEq, scale::Encode, scale::Decode, ink::storage::traits::StorageLayout,
    )]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct MarketReport {
        pub generated_at: u64,
        pub metrics: MarketMetrics,
        pub trend: MarketTrend,
        pub sentiment: MarketSentiment,
        pub insights: String,
    }

    #[ink(storage)]
    pub struct AnalyticsDashboard {
        /// Administrator of the analytics dashboard
        admin: AccountId,
        /// Current market metrics
        current_metrics: MarketMetrics,
        /// Historical market trends
        historical_trends: ink::storage::Mapping<u64, MarketTrend>,
        /// Trend count
        trend_count: u64,
        /// Sentiments per property
        property_sentiments: ink::storage::Mapping<u64, MarketSentiment>,
        /// Overall aggregated sentiment
        overall_sentiment: MarketSentiment,
        /// Owner portfolio holdings by property type
        portfolio_positions: ink::storage::Mapping<AccountId, Vec<PortfolioPosition>>,
        /// Property-type specific market trends for rebalancing
        property_type_trends: ink::storage::Mapping<propchain_traits::PropertyType, MarketTrend>,
        /// Benchmark performance for property types against a basket of reference indices
        benchmark_indices: ink::storage::Mapping<propchain_traits::PropertyType, i32>,
        /// Pending admin key rotation request (Issue #496)
        pending_admin_rotation: Option<propchain_traits::KeyRotationRequest>,
    }

    /// Errors for the analytics contract.
    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum AnalyticsError {
        Unauthorized,
        // Admin key rotation (Issue #496)
        KeyRotationCooldown,
        KeyRotationExpired,
        NoPendingRotation,
        RotationUnauthorized,
        RequestExpired,
        BatchSizeExceeded,
    }

    // ── Admin Key Rotation Events (Issue #496) ────────────────────────────────

    #[ink(event)]
    pub struct AdminRotationRequested {
        #[ink(topic)]
        old_admin: AccountId,
        #[ink(topic)]
        new_admin: AccountId,
        effective_at_block: u32,
    }

    #[ink(event)]
    pub struct AdminRotationConfirmed {
        #[ink(topic)]
        old_admin: AccountId,
        #[ink(topic)]
        new_admin: AccountId,
    }

    #[ink(event)]
    pub struct AdminRotationCancelled {
        #[ink(topic)]
        old_admin: AccountId,
        cancelled_by: AccountId,
    }
    #[ink(event)]
    pub struct BatchMetricsUpdated {
        #[ink(topic)]
        count: u64,
    }

    impl AnalyticsDashboard {
        #[ink(constructor)]
        pub fn new() -> Self {
            let caller = Self::env().caller();
            Self {
                admin: caller,
                current_metrics: MarketMetrics {
                    average_price: 0,
                    total_volume: 0,
                    properties_listed: 0,
                },
                historical_trends: ink::storage::Mapping::default(),
                trend_count: 0,
                property_sentiments: ink::storage::Mapping::default(),
                overall_sentiment: MarketSentiment {
                    bull_volume: 0,
                    bear_volume: 0,
                    bull_bear_ratio_bips: 5000,
                },
                portfolio_positions: ink::storage::Mapping::default(),
                property_type_trends: ink::storage::Mapping::default(),
                benchmark_indices: ink::storage::Mapping::default(),
                pending_admin_rotation: None,
            }
        }

        /// Implement property market metrics calculation (average price, volume, etc.)
        #[ink(message)]
        pub fn get_market_metrics(&self) -> MarketMetrics {
            self.current_metrics.clone()
        }

        #[ink(message)]
        pub fn update_market_metrics(
            &mut self,
            average_price: u128,
            total_volume: u128,
            properties_listed: u64,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            self.current_metrics = MarketMetrics {
                average_price,
                total_volume,
                properties_listed,
            };
            Ok(())
        }

        /// Batch update multiple market metrics in a single transaction.
        #[ink(message)]
        pub fn batch_update_metrics(
            &mut self,
            updates: Vec<MetricUpdate>,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            if updates.len() > MAX_BATCH_SIZE {
                return Err(AnalyticsError::BatchSizeExceeded);
            }
            for upd in updates.iter() {
                self.current_metrics = MarketMetrics {
                    average_price: upd.average_price,
                    total_volume: upd.total_volume,
                    properties_listed: upd.properties_listed,
                };
            }
            self.env().emit_event(BatchMetricsUpdated {
                count: updates.len() as u64,
            });
            Ok(())
        }

        /// Batch add multiple market trends in a single transaction.
        #[ink(message)]
        pub fn batch_add_trends(&mut self, trends: Vec<MarketTrend>) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            if trends.len() > MAX_BATCH_SIZE {
                return Err(AnalyticsError::BatchSizeExceeded);
            }
            for trend in trends.iter() {
                self.historical_trends.insert(self.trend_count, trend);
                self.trend_count += 1;
            }
            self.env().emit_event(BatchMetricsUpdated {
                count: trends.len() as u64,
            });
            Ok(())
        }

        /// Create market trend analysis with historical data.
        ///
        /// Admin only; returns [`AnalyticsError::Unauthorized`] for any other caller.
        #[ink(message)]
        pub fn add_market_trend(&mut self, trend: MarketTrend) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            self.historical_trends.insert(self.trend_count, &trend);
            self.trend_count += 1;
            Ok(())
        }
        #[ink(message)]
        pub fn get_historical_trends(&self) -> Vec<MarketTrend> {
            let mut trends = Vec::new();
            for i in 0..self.trend_count {
                if let Some(trend) = self.historical_trends.get(i) {
                    trends.push(trend);
                }
            }
            trends
        }

        /// Derive human-readable insights from the report's own data instead
        /// of shipping a hardcoded sentence.
        ///
        /// The text reflects the latest trend direction (price / volume) and
        /// the aggregated crowd sentiment, so materially different market
        /// states produce different insights.
        fn derive_insights(&self, trend: &MarketTrend) -> String {
            let mut parts: Vec<String> = Vec::new();

            if trend.price_change_percentage > 0 {
                parts.push(String::from("prices are trending upward"));
            } else if trend.price_change_percentage < 0 {
                parts.push(String::from("prices are trending downward"));
            } else {
                parts.push(String::from("prices are stable"));
            }

            if trend.volume_change_percentage > 0 {
                parts.push(String::from("trading volume is increasing"));
            } else if trend.volume_change_percentage < 0 {
                parts.push(String::from("trading volume is decreasing"));
            } else {
                parts.push(String::from("trading volume is flat"));
            }

            let total_volume = self
                .overall_sentiment
                .bull_volume
                .saturating_add(self.overall_sentiment.bear_volume);
            if total_volume == 0 {
                parts.push(String::from("no crowd sentiment data available yet"));
            } else if self.overall_sentiment.bull_volume > self.overall_sentiment.bear_volume {
                parts.push(String::from("crowd sentiment leans bullish"));
            } else if self.overall_sentiment.bear_volume > self.overall_sentiment.bull_volume {
                parts.push(String::from("crowd sentiment leans bearish"));
            } else {
                parts.push(String::from("crowd sentiment is evenly split"));
            }

            let mut text = parts.join(", ");
            text.push('.');
            text
        }

        /// Create automated market reports generation
        #[ink(message)]
        pub fn generate_market_report(&self) -> MarketReport {
            let latest_trend = if self.trend_count > 0 {
                self.historical_trends
                    .get(self.trend_count - 1)
                    .unwrap_or(MarketTrend {
                        period_start: 0,
                        period_end: 0,
                        price_change_percentage: 0,
                        volume_change_percentage: 0,
                    })
            } else {
                MarketTrend {
                    period_start: 0,
                    period_end: 0,
                    price_change_percentage: 0,
                    volume_change_percentage: 0,
                }
            };

            let insights = self.derive_insights(&latest_trend);
            MarketReport {
                generated_at: self.env().block_timestamp(),
                metrics: self.current_metrics.clone(),
                trend: latest_trend,
                sentiment: self.overall_sentiment.clone(),
                insights,
            }
        }

        /// Update market sentiment from prediction markets.
        ///
        /// Admin only (or an authorized prediction-market integration once such
        /// a role exists); returns [`AnalyticsError::Unauthorized`] otherwise.
        #[ink(message)]
        pub fn update_market_sentiment(
            &mut self,
            property_id: u64,
            bull_volume: u128,
            bear_volume: u128,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?; // Prediction market or admin updates this
            let total_volume = bull_volume + bear_volume;
            let ratio = (bull_volume * 10000)
                .checked_div(total_volume)
                .map(|n| n as u32)
                .unwrap_or(5000); // default unbiased

            let new_sentiment = MarketSentiment {
                bull_volume,
                bear_volume,
                bull_bear_ratio_bips: ratio,
            };

            self.property_sentiments.insert(property_id, &new_sentiment);

            // Update overall recursively or by moving average
            self.overall_sentiment.bull_volume = self
                .overall_sentiment
                .bull_volume
                .saturating_add(bull_volume);
            self.overall_sentiment.bear_volume = self
                .overall_sentiment
                .bear_volume
                .saturating_add(bear_volume);

            let total_overall =
                self.overall_sentiment.bull_volume + self.overall_sentiment.bear_volume;
            // Preserve previous ratio when total is zero (matches original `if total_overall > 0` skip semantics).
            self.overall_sentiment.bull_bear_ratio_bips = (self.overall_sentiment.bull_volume
                * 10000)
                .checked_div(total_overall)
                .map(|n| n as u32)
                .unwrap_or(self.overall_sentiment.bull_bear_ratio_bips);
            Ok(())
        }

        /// Update portfolio positions for an owner.
        ///
        /// Admin only; returns [`AnalyticsError::Unauthorized`] for any other caller.
        #[ink(message)]
        pub fn set_portfolio_positions(
            &mut self,
            owner: AccountId,
            positions: Vec<PortfolioPosition>,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            self.portfolio_positions.insert(owner, &positions);
            Ok(())
        }

        /// Retrieve portfolio positions for an owner.
        #[ink(message)]
        pub fn get_portfolio_positions(&self, owner: AccountId) -> Vec<PortfolioPosition> {
            self.portfolio_positions.get(owner).unwrap_or_default()
        }

        /// Update property-type market trends used for portfolio rebalancing recommendations.
        ///
        /// Admin only; returns [`AnalyticsError::Unauthorized`] for any other caller.
        #[ink(message)]
        pub fn update_property_type_trend(
            &mut self,
            property_type: propchain_traits::PropertyType,
            trend: MarketTrend,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            self.property_type_trends.insert(property_type, &trend);
            Ok(())
        }

        /// Get the stored market trend for a specific property type.
        #[ink(message)]
        pub fn get_property_type_trend(
            &self,
            property_type: propchain_traits::PropertyType,
        ) -> MarketTrend {
            self.property_type_trends
                .get(property_type)
                .unwrap_or(MarketTrend {
                    period_start: 0,
                    period_end: 0,
                    price_change_percentage: 0,
                    volume_change_percentage: 0,
                })
        }

        /// Update the benchmark index for a property type against a basket of reference indices.
        ///
        /// Admin only; returns [`AnalyticsError::Unauthorized`] for any other caller.
        #[ink(message)]
        pub fn update_benchmark_index(
            &mut self,
            property_type: propchain_traits::PropertyType,
            performance_change_percentage: i32,
        ) -> Result<(), AnalyticsError> {
            self.ensure_admin()?;
            self.benchmark_indices
                .insert(property_type, &performance_change_percentage);
            Ok(())
        }

        /// Get the stored benchmark index for a property type.
        #[ink(message)]
        pub fn get_benchmark_index(&self, property_type: propchain_traits::PropertyType) -> i32 {
            self.benchmark_indices.get(property_type).unwrap_or(0)
        }

        /// Get portfolio rebalancing suggestions for an owner.
        #[ink(message)]
        pub fn get_rebalancing_suggestions(&self, owner: AccountId) -> Vec<RebalancingSuggestion> {
            let positions = self.get_portfolio_positions(owner);
            let total_value: u128 = positions.iter().map(|p| p.value).sum();
            if total_value == 0 {
                return Vec::new();
            }

            let mut target_scores = Vec::new();
            let mut total_score: u128 = 0;
            for position in positions.iter() {
                let trend = self.get_property_type_trend(position.property_type.clone());
                let benchmark_change = self.get_benchmark_index(position.property_type.clone());
                let normalized_trend = 100i128
                    + (trend.price_change_percentage as i128 * 2)
                    + (trend.volume_change_percentage as i128 / 5);
                let benchmark_gap = (trend.price_change_percentage as i128
                    - benchmark_change as i128)
                    .saturating_mul(3)
                    + (trend.volume_change_percentage as i128 / 2);
                let score = (normalized_trend - benchmark_gap).clamp(50, 150) as u128;
                target_scores.push((position.property_type.clone(), score));
                total_score = total_score.saturating_add(score);
            }

            target_scores
                .into_iter()
                .map(|(property_type, score)| {
                    let target_bips = (score * 10000)
                        .checked_div(total_score)
                        .map(|n| n as u32)
                        .unwrap_or(0);
                    let current_value = positions
                        .iter()
                        .find(|p| p.property_type == property_type)
                        .map(|p| p.value)
                        .unwrap_or(0);
                    let current_bips = ((current_value * 10000) / total_value) as u32;
                    let diff = current_bips as i32 - target_bips as i32;
                    let benchmark_change = self.get_benchmark_index(property_type.clone());
                    let benchmark_gap = (self
                        .get_property_type_trend(property_type.clone())
                        .price_change_percentage
                        - benchmark_change)
                        .abs();
                    let recommendation = if diff > 200 {
                        String::from(
                            "Overweight: reduce exposure because this allocation is above the benchmark-based target.",
                        )
                    } else if diff < -200 {
                        String::from(
                            "Underweight: increase exposure because this allocation is below the benchmark-based target.",
                        )
                    } else if benchmark_gap > 4 {
                        String::from(
                            "Benchmark lag: rebalance toward stronger-performing segments.",
                        )
                    } else {
                        String::from("Aligned with target allocation and benchmark index.")
                    };
                    RebalancingSuggestion {
                        property_type,
                        current_allocation_bips: current_bips,
                        target_allocation_bips: target_bips,
                        recommendation,
                    }
                })
                .collect()
        }

        /// Get a health score for an owner's portfolio from 0 to 100.
        #[ink(message)]
        pub fn get_portfolio_health_score(&self, owner: AccountId) -> u8 {
            let positions = self.get_portfolio_positions(owner);
            let total_value: u128 = positions.iter().map(|p| p.value).sum();
            if total_value == 0 {
                return 0;
            }

            let mut distinct_types: Vec<propchain_traits::PropertyType> = Vec::new();
            let mut max_share_bips: u32 = 0;
            let mut trend_total: i32 = 0;
            let mut benchmark_penalty: i32 = 0;
            for position in positions.iter() {
                if !distinct_types.contains(&position.property_type) {
                    distinct_types.push(position.property_type.clone());
                }
                let share_bips = ((position.value * 10000) / total_value) as u32;
                max_share_bips = max_share_bips.max(share_bips);
                let trend = self.get_property_type_trend(position.property_type.clone());
                let benchmark_change = self.get_benchmark_index(position.property_type.clone());
                trend_total += trend.price_change_percentage;
                benchmark_penalty +=
                    ((trend.price_change_percentage - benchmark_change).abs() / 2).min(15);
            }

            let distinct_bonus = (distinct_types.len() as u8).saturating_mul(10).min(40);
            let concentration_penalty = if max_share_bips > 4000 {
                ((max_share_bips - 4000) / 100) as u8
            } else {
                0
            };
            let trend_bonus =
                (trend_total / (distinct_types.len().max(1) as i32)).clamp(-10, 10) as i8;
            let mut score = 50i32 + distinct_bonus as i32 - concentration_penalty as i32
                + trend_bonus as i32
                - benchmark_penalty;
            score = score.clamp(0, 100);
            score as u8
        }

        /// Add gas usage optimization recommendations
        #[ink(message)]
        pub fn get_gas_optimization_recommendations(&self) -> String {
            String::from("Use batched operations and limit nested looping over dynamic collections (e.g. vectors). Store large items in Mappings instead of Vecs.")
        }

        /// Get admin address
        #[ink(message)]
        pub fn get_admin(&self) -> AccountId {
            self.admin
        }

        /// Ensure only the admin can modify metrics.
        ///
        /// Returns a typed [`AnalyticsError::Unauthorized`] instead of
        /// panicking so integrators can distinguish authorization failures.
        fn ensure_admin(&self) -> Result<(), AnalyticsError> {
            if self.env().caller() != self.admin {
                return Err(AnalyticsError::Unauthorized);
            }
            Ok(())
        }

        // ── Admin Key Rotation (Issue #496) ──────────────────────────────────

        /// Initiate two-step admin rotation with timelock cooldown.
        ///
        /// Only the current admin may call this. The nominated `new_admin` must
        /// confirm after `KEY_ROTATION_COOLDOWN_BLOCKS` blocks have elapsed.
        #[ink(message)]
        pub fn request_admin_rotation(
            &mut self,
            new_admin: AccountId,
        ) -> Result<(), AnalyticsError> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(AnalyticsError::Unauthorized);
            }
            if self.pending_admin_rotation.is_some() {
                return Err(AnalyticsError::KeyRotationCooldown);
            }

            let block = self.env().block_number();
            let effective_at =
                block.saturating_add(propchain_traits::constants::KEY_ROTATION_COOLDOWN_BLOCKS);

            self.pending_admin_rotation = Some(propchain_traits::KeyRotationRequest {
                old_account: caller,
                new_account: new_admin,
                requested_at: block,
                effective_at,
                confirmed: false,
            });

            self.env().emit_event(AdminRotationRequested {
                old_admin: caller,
                new_admin,
                effective_at_block: effective_at,
            });
            Ok(())
        }

        /// Confirm a pending admin rotation after the cooldown period.
        ///
        /// Must be called by the nominated new admin.
        #[ink(message)]
        pub fn confirm_admin_rotation(&mut self) -> Result<(), AnalyticsError> {
            let caller = self.env().caller();
            let block = self.env().block_number();

            let request = self
                .pending_admin_rotation
                .as_ref()
                .ok_or(AnalyticsError::NoPendingRotation)?;

            if request.new_account != caller {
                return Err(AnalyticsError::RotationUnauthorized);
            }
            if block < request.effective_at {
                return Err(AnalyticsError::KeyRotationCooldown);
            }
            let expiry = request
                .effective_at
                .saturating_add(propchain_traits::constants::KEY_ROTATION_EXPIRY_BLOCKS);
            if block > expiry {
                self.pending_admin_rotation = None;
                return Err(AnalyticsError::RequestExpired);
            }

            let old_admin = request.old_account;
            self.admin = caller;
            self.pending_admin_rotation = None;

            self.env().emit_event(AdminRotationConfirmed {
                old_admin,
                new_admin: caller,
            });
            Ok(())
        }

        /// Cancel a pending admin rotation.
        ///
        /// Either the current admin or the nominated new admin may cancel.
        #[ink(message)]
        pub fn cancel_admin_rotation(&mut self) -> Result<(), AnalyticsError> {
            let caller = self.env().caller();
            let request = self
                .pending_admin_rotation
                .as_ref()
                .ok_or(AnalyticsError::NoPendingRotation)?;

            if caller != request.old_account && caller != request.new_account {
                return Err(AnalyticsError::RotationUnauthorized);
            }

            let old_admin = request.old_account;
            self.pending_admin_rotation = None;

            self.env().emit_event(AdminRotationCancelled {
                old_admin,
                cancelled_by: caller,
            });
            Ok(())
        }

        /// Get the pending admin rotation request, if any.
        #[ink(message)]
        pub fn get_pending_admin_rotation(&self) -> Option<propchain_traits::KeyRotationRequest> {
            self.pending_admin_rotation.clone()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn trend(price: i32, volume: i32) -> MarketTrend {
            MarketTrend {
                period_start: 0,
                period_end: 100,
                price_change_percentage: price,
                volume_change_percentage: volume,
            }
        }

        /// Insights must be derived from report data, not hardcoded:
        /// materially different market states produce different text.
        #[ink::test]
        fn insights_differ_between_market_states() {
            let mut bullish = AnalyticsDashboard::new();
            bullish
                .add_market_trend(trend(5, 10))
                .expect("trend accepted");
            bullish
                .update_market_sentiment(1, 800, 200)
                .expect("sentiment accepted");
            let bull_report = bullish.generate_market_report();
            assert!(bull_report.insights.contains("upward"));
            assert!(bull_report.insights.contains("increasing"));
            assert!(bull_report.insights.contains("bullish"));

            let mut bearish = AnalyticsDashboard::new();
            bearish
                .add_market_trend(trend(-7, -3))
                .expect("trend accepted");
            bearish
                .update_market_sentiment(1, 150, 850)
                .expect("sentiment accepted");
            let bear_report = bearish.generate_market_report();
            assert!(bear_report.insights.contains("downward"));
            assert!(bear_report.insights.contains("decreasing"));
            assert!(bear_report.insights.contains("bearish"));
            assert_ne!(bull_report.insights, bear_report.insights);
        }

        #[ink::test]
        fn insights_without_data_mention_stability_and_missing_sentiment() {
            let contract = AnalyticsDashboard::new();
            let report = contract.generate_market_report();
            assert!(report.insights.contains("stable"));
            assert!(report.insights.contains("no crowd sentiment data"));
        }

        type Environment = ink::env::DefaultEnvironment;

        fn accounts() -> ink::env::test::DefaultAccounts<Environment> {
            ink::env::test::default_accounts::<Environment>()
        }

        fn set_caller(caller: AccountId) {
            ink::env::test::set_caller::<Environment>(caller);
        }

        fn sample_trend() -> MarketTrend {
            MarketTrend {
                period_start: 1_000,
                period_end: 2_000,
                price_change_percentage: 5,
                volume_change_percentage: 10,
            }
        }

        fn admin_contract() -> AnalyticsDashboard {
            AnalyticsDashboard::new()
        }

        #[ink::test]
        fn unauthorized_update_market_metrics_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.update_market_metrics(100, 200, 3),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_batch_update_metrics_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.batch_update_metrics(Vec::new()),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_batch_add_trends_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.batch_add_trends(Vec::new()),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_add_market_trend_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.add_market_trend(sample_trend()),
                Err(AnalyticsError::Unauthorized)
            );
            assert_eq!(c.get_historical_trends().len(), 0);
        }

        #[ink::test]
        fn unauthorized_update_market_sentiment_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.update_market_sentiment(1, 100, 100),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_set_portfolio_positions_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.set_portfolio_positions(accounts.alice, Vec::new()),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_update_property_type_trend_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.update_property_type_trend(
                    propchain_traits::PropertyType::Residential,
                    sample_trend()
                ),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn unauthorized_update_benchmark_index_gets_typed_error() {
            let accounts = accounts();
            let mut c = admin_contract();
            set_caller(accounts.bob);
            assert_eq!(
                c.update_benchmark_index(propchain_traits::PropertyType::Residential, 7),
                Err(AnalyticsError::Unauthorized)
            );
        }

        #[ink::test]
        fn admin_succeeds_on_all_gated_messages() {
            let accounts = accounts();
            let mut c = admin_contract();
            assert_eq!(c.update_market_metrics(150, 300, 4), Ok(()));
            assert_eq!(c.get_market_metrics().average_price, 150);
            assert_eq!(c.add_market_trend(sample_trend()), Ok(()));
            assert_eq!(c.get_historical_trends().len(), 1);
            assert_eq!(
                c.batch_update_metrics(vec![MetricUpdate {
                    average_price: 160,
                    total_volume: 320,
                    properties_listed: 5
                }]),
                Ok(())
            );
            assert_eq!(c.batch_add_trends(vec![sample_trend()]), Ok(()));
            assert_eq!(c.get_historical_trends().len(), 2);
            assert_eq!(c.update_market_sentiment(1, 400, 100), Ok(()));
            assert_eq!(c.overall_sentiment.bull_volume, 400);
            let positions = vec![PortfolioPosition {
                property_type: propchain_traits::PropertyType::Residential,
                value: 1_000,
            }];
            assert_eq!(c.set_portfolio_positions(accounts.alice, positions), Ok(()));
            assert_eq!(c.get_portfolio_positions(accounts.alice).len(), 1);
            assert_eq!(
                c.update_property_type_trend(
                    propchain_traits::PropertyType::Commercial,
                    sample_trend()
                ),
                Ok(())
            );
            assert_eq!(
                c.get_property_type_trend(propchain_traits::PropertyType::Commercial)
                    .price_change_percentage,
                5
            );
            assert_eq!(
                c.update_benchmark_index(propchain_traits::PropertyType::Commercial, 9),
                Ok(())
            );
            assert_eq!(
                c.get_benchmark_index(propchain_traits::PropertyType::Commercial),
                9
            );
        }
    }
}
