use crate::utils::string_enum;

string_enum! {
    /// Every fiat currency in the CSGOTrader exchange-rate feed.
    pub enum Currency {
        Aed = "AED",
        Ars = "ARS",
        Aud = "AUD",
        Bgn = "BGN",
        Brl = "BRL",
        Cad = "CAD",
        Chf = "CHF",
        Clp = "CLP",
        Cny = "CNY",
        Cop = "COP",
        Crc = "CRC",
        Czk = "CZK",
        Dkk = "DKK",
        Eur = "EUR",
        Gbp = "GBP",
        Gel = "GEL",
        Hkd = "HKD",
        Huf = "HUF",
        Idr = "IDR",
        Ils = "ILS",
        Inr = "INR",
        Isk = "ISK",
        Jpy = "JPY",
        Krw = "KRW",
        Kwd = "KWD",
        Kzt = "KZT",
        Mxn = "MXN",
        Myr = "MYR",
        Nok = "NOK",
        Nzd = "NZD",
        Pen = "PEN",
        Php = "PHP",
        Pln = "PLN",
        Qar = "QAR",
        Ron = "RON",
        Rub = "RUB",
        Sar = "SAR",
        Sek = "SEK",
        Sgd = "SGD",
        Thb = "THB",
        Try = "TRY",
        Twd = "TWD",
        Uah = "UAH",
        Usd = "USD",
        Uyu = "UYU",
        Vnd = "VND",
        Zar = "ZAR",
    }
}
pub const DEFAULT_CURRENCY: Currency = Currency::Usd;

string_enum! {
    pub enum Marketplace {
        Skinport = "skinport",
        Steam = "steam",
        Buff163 = "buff163",
        Csfloat = "csfloat",
        Csmoney = "csmoney",
        Youpin = "youpin",
        Lisskins = "lisskins",
    }
}
pub const DEFAULT_MARKETPLACE: Marketplace = Marketplace::Buff163;
/// History recorded before marketplaces existed was priced from this one.
pub const LEGACY_HISTORY_MARKETPLACE: Marketplace = Marketplace::Skinport;

pub const SETTINGS_STORAGE_KEY: &str = "openinventory:settings";
/// Pre-split settings stored the colour scheme under this key.
pub const LEGACY_THEME_KEY: &str = "theme";

string_enum! {
    /// How close to a skin's min/max float still counts as a low/high float highlight, in percent
    /// of the skin's range.
    pub enum FloatThresholdId {
        Off = "off",
        One = "1",
        Three = "3",
        Five = "5",
        Ten = "10",
    }
}
pub const DEFAULT_FLOAT_THRESHOLD: FloatThresholdId = FloatThresholdId::Three;

impl FloatThresholdId {
    /// Share of the skin's float range at each end; 0 turns the highlight off.
    pub const fn fraction(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::One => 0.01,
            Self::Three => 0.03,
            Self::Five => 0.05,
            Self::Ten => 0.1,
        }
    }
}
