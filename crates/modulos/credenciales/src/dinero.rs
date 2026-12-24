//! Dónde no se usa el banco. La lista nunca es completa: por eso además se pregunta cada vez.

/// Partes de un nombre que casi siempre son dinero.
const SUENA: &[&str] =
    &["banc", "bank", "crypto", "cripto", "bitcoin", "wallet", "broker", "casadebolsa", "trading", "casino", "forex"];
/// Una parte completa del dominio, sin la terminación.
const SITIOS: &[&str] = &[
    "bbva",
    "banamex",
    "citibanamex",
    "citi",
    "santander",
    "banorte",
    "hsbc",
    "scotiabank",
    "inbursa",
    "bajionet",
    "nu",
    "nubank",
    "stori",
    "klar",
    "platacard",
    "mercadopago",
    "paypal",
    "wise",
    "revolut",
    "n26",
    "stripe",
    "square",
    "venmo",
    "cash",
    "zelle",
    "chase",
    "wellsfargo",
    "capitalone",
    "americanexpress",
    "amex",
    "discover",
    "visa",
    "mastercard",
    "gbm",
    "cetesdirecto",
    "actinver",
    "vanguard",
    "fidelity",
    "schwab",
    "robinhood",
    "etrade",
    "interactivebrokers",
    "binance",
    "coinbase",
    "kraken",
    "bitso",
    "bybit",
    "okx",
    "metamask",
];

pub fn es_de_dinero(sitio: &str) -> bool {
    let nombre = sitio.split(':').next().unwrap_or_default().to_ascii_lowercase();
    let partes: Vec<&str> = nombre.split('.').collect();
    let Some((_, partes)) = partes.split_last() else { return false };
    partes.iter().any(|p| SITIOS.contains(p) || SUENA.iter().any(|s| p.contains(s)))
}
