use crate::SdkError;

#[allow(dead_code, clippy::wrong_self_convention)]
#[rustfmt::skip]
#[path = "../vendor/codec.rs"]
mod canonical;

pub use canonical::IntentKind;
pub const ORDER_LEN: usize = canonical::ORDER_LEN;
pub const SIGNING_MESSAGE_LEN: usize = 93;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderIntent {
    pub kind: IntentKind,
    pub market: u16,
    pub side: u8,
    pub qty: u64,
    pub price_e12: u64,
    pub sl_e12: u64,
    pub tp_e12: u64,
    pub target_nonce: u32,
    pub client_time: i64,
}

pub fn encode_order(order: &OrderIntent) -> Result<[u8; ORDER_LEN], SdkError> {
    if order.side > 1 {
        return Err(SdkError::InvalidOrder);
    }
    Ok(canonical::OrderIntent {
        kind: order.kind,
        market: order.market,
        side: order.side,
        qty: order.qty,
        price_e12: order.price_e12,
        sl_e12: order.sl_e12,
        tp_e12: order.tp_e12,
        target_nonce: order.target_nonce,
        client_time: order.client_time,
    }
    .to_bytes())
}

pub fn decode_order(bytes: &[u8]) -> Result<OrderIntent, SdkError> {
    let order = canonical::OrderIntent::from_bytes(bytes).ok_or(SdkError::InvalidOrder)?;
    Ok(OrderIntent {
        kind: order.kind,
        market: order.market,
        side: order.side,
        qty: order.qty,
        price_e12: order.price_e12,
        sl_e12: order.sl_e12,
        tp_e12: order.tp_e12,
        target_nonce: order.target_nonce,
        client_time: order.client_time,
    })
}

pub fn signing_message(
    account: &[u8; 32],
    nonce: u32,
    order: &[u8],
) -> Result<[u8; SIGNING_MESSAGE_LEN], SdkError> {
    decode_order(order)?;
    if nonce == 0 {
        return Err(SdkError::ReservedNonce);
    }
    canonical::signing_message(account, nonce, order)
        .try_into()
        .map_err(|_| SdkError::InvalidOrder)
}
