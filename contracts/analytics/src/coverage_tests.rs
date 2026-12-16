//! Additional deterministic coverage for the analytics dashboard contract:
//! batch boundaries, counters and sentiment accounting.

use crate::propchain_analytics::{
    AnalyticsDashboard, AnalyticsError, MarketTrend, MetricUpdate,
};
use ink::prelude::vec::Vec;

type Env = ink::env::DefaultEnvironment;

fn accounts() -> ink::env::test::DefaultAccounts<Env> {
    ink::env::test::default_accounts::<Env>()
}

fn mk_trend(start: u64) -> MarketTrend {
    MarketTrend {
        period_start: start,
        period_end: start + 10,
        price_change_percentage: 1,
        volume_change_percentage: 2,
    }
}

fn mk_update(price: u128) -> MetricUpdate {
    MetricUpdate {
        average_price: price,
        total_volume: price * 2,
        properties_listed: 7,
    }
}

#[ink::test]
fn batch_update_metrics_accepts_max_size_and_last_entry_wins() {
    let mut c = AnalyticsDashboard::new();
    let updates: Vec<MetricUpdate> = (1..=20u128).map(mk_update).collect();
    assert_eq!(c.batch_update_metrics(updates), Ok(()));
    let m = c.get_market_metrics();
    assert_eq!(m.average_price, 20);
    assert_eq!(m.total_volume, 40);
    assert_eq!(m.properties_listed, 7);
}

#[ink::test]
fn batch_update_metrics_rejects_oversized_batch_and_keeps_state() {
    let mut c = AnalyticsDashboard::new();
    let updates: Vec<MetricUpdate> = (1..=21u128).map(mk_update).collect();
    assert_eq!(
        c.batch_update_metrics(updates),
        Err(AnalyticsError::BatchSizeExceeded)
    );
    assert_eq!(c.get_market_metrics().average_price, 0);
}

#[ink::test]
fn batch_update_metrics_empty_batch_leaves_metrics_unchanged() {
    let mut c = AnalyticsDashboard::new();
    assert_eq!(c.update_market_metrics(5, 6, 7), Ok(()));
    assert_eq!(c.batch_update_metrics(Vec::new()), Ok(()));
    let m = c.get_market_metrics();
    assert_eq!((m.average_price, m.total_volume, m.properties_listed), (5, 6, 7));
}

#[ink::test]
fn batch_add_trends_preserves_order_and_rejects_oversized() {
    let mut c = AnalyticsDashboard::new();
    let trends: Vec<MarketTrend> = (0..3u64).map(mk_trend).collect();
    assert_eq!(c.batch_add_trends(trends), Ok(()));
    let stored = c.get_historical_trends();
    assert_eq!(stored.len(), 3);
    assert_eq!(stored[0].period_start, 0);
    assert_eq!(stored[2].period_start, 2);

    let too_many: Vec<MarketTrend> = (0..21u64).map(mk_trend).collect();
    assert_eq!(
        c.batch_add_trends(too_many),
        Err(AnalyticsError::BatchSizeExceeded)
    );
    assert_eq!(c.get_historical_trends().len(), 3);
}

#[ink::test]
fn trend_counter_continues_across_single_and_batch_adds() {
    let mut c = AnalyticsDashboard::new();
    assert_eq!(c.add_market_trend(mk_trend(100)), Ok(()));
    assert_eq!(c.batch_add_trends(ink::prelude::vec![mk_trend(200)]), Ok(()));
    let stored = c.get_historical_trends();
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[1].period_start, 200);
    assert_eq!(c.generate_market_report().trend.period_start, 200);
}

#[ink::test]
fn non_admin_cannot_batch_and_state_is_untouched() {
    let a = accounts();
    let mut c = AnalyticsDashboard::new();
    ink::env::test::set_caller::<Env>(a.bob);
    assert_eq!(
        c.batch_add_trends(ink::prelude::vec![mk_trend(1)]),
        Err(AnalyticsError::Unauthorized)
    );
    assert!(c.get_historical_trends().is_empty());
}

#[ink::test]
fn sentiment_accumulates_and_zero_volume_keeps_default_ratio() {
    let mut c = AnalyticsDashboard::new();
    assert_eq!(c.update_market_sentiment(1, 0, 0), Ok(()));
    let r = c.generate_market_report();
    assert_eq!(r.sentiment.bull_bear_ratio_bips, 5000);

    assert_eq!(c.update_market_sentiment(1, 300, 100), Ok(()));
    assert_eq!(c.update_market_sentiment(2, 100, 100), Ok(()));
    let s = c.generate_market_report().sentiment;
    assert_eq!(s.bull_volume, 400);
    assert_eq!(s.bear_volume, 200);
    assert_eq!(s.bull_bear_ratio_bips, 6666);
}

#[ink::test]
fn admin_is_deployer() {
    let a = accounts();
    let c = AnalyticsDashboard::new();
    assert_eq!(c.get_admin(), a.alice);
    assert!(c.get_pending_admin_rotation().is_none());
}
