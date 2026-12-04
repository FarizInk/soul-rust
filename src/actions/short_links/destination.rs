use std::collections::HashSet;

/// soul's `BuildDestinationUrl`: merges the raw incoming query string (UTM params,
/// fbclid...) into the destination without re-encoding either side. Destination pairs
/// stay byte for byte, except keys the incoming query also sets, where the incoming
/// value wins. The fragment is kept.
pub fn build_destination_url(destination: &str, incoming_query: Option<&str>) -> String {
    let incoming = pairs(incoming_query.unwrap_or_default());
    if incoming.is_empty() {
        return destination.to_owned();
    }

    let (without_fragment, fragment) = match destination.split_once('#') {
        Some((url, fragment)) => (url, Some(fragment)),
        None => (destination, None),
    };
    let (base, query) = without_fragment.split_once('?').unwrap_or((without_fragment, ""));

    let incoming_keys: HashSet<Vec<u8>> = incoming.iter().map(|pair| key(pair)).collect();
    let kept = pairs(query)
        .into_iter()
        .filter(|pair| !incoming_keys.contains(&key(pair)));
    let merged: Vec<&str> = kept.chain(incoming).collect();

    let mut url = format!("{base}?{}", merged.join("&"));
    if let Some(fragment) = fragment {
        url.push('#');
        url.push_str(fragment);
    }

    url
}

fn pairs(query: &str) -> Vec<&str> {
    query.split('&').filter(|pair| !pair.is_empty()).collect()
}

fn key(pair: &str) -> Vec<u8> {
    url_decode(pair.split_once('=').map_or(pair, |(key, _)| key))
}

/// PHP's `urldecode`: `+` is a space, `%XX` is a byte, and a malformed `%` stays as is.
fn url_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = bytes
            .get(i + 1..i + 3)
            .and_then(|pair| Some(hex(pair[0])? * 16 + hex(pair[1])?));
        match (bytes[i], escaped) {
            (b'+', _) => decoded.push(b' '),
            (b'%', Some(byte)) => {
                decoded.push(byte);
                i += 2;
            }
            (byte, _) => decoded.push(byte),
        }
        i += 1;
    }

    decoded
}

fn hex(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).and_then(|digit| u8::try_from(digit).ok())
}
