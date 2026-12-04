//! soul's `tests/Unit/ShortLink/BuildDestinationUrlTest.php`.

use app::actions::short_links::build_destination_url;

#[test]
fn keeps_the_destination_untouched_without_an_incoming_query() {
    for incoming in [None, Some(""), Some("&&")] {
        assert_eq!(
            build_destination_url("https://x.test/a?q=Monas+Jakarta#top", incoming),
            "https://x.test/a?q=Monas+Jakarta#top"
        );
    }
}

#[test]
fn appends_incoming_params_without_re_encoding_the_destination_query() {
    assert_eq!(
        build_destination_url(
            "https://maps.test/search?query=Monas+Jakarta&a=1&a=2&flag&x=",
            Some("fbclid=AbC-123")
        ),
        "https://maps.test/search?query=Monas+Jakarta&a=1&a=2&flag&x=&fbclid=AbC-123"
    );
}

#[test]
fn lets_the_incoming_value_win_on_a_key_clash_and_keeps_the_fragment() {
    assert_eq!(
        build_destination_url("https://x.test/a?ref=x&utm_source=old#top", Some("utm_source=wa")),
        "https://x.test/a?ref=x&utm_source=wa#top"
    );
}

#[test]
fn passes_incoming_params_through_byte_for_byte() {
    assert_eq!(
        build_destination_url("https://x.test/", Some("q=a+b&empty=&dot.key=1")),
        "https://x.test/?q=a+b&empty=&dot.key=1"
    );
}

#[test]
fn drops_every_destination_value_of_a_clashing_repeated_key() {
    assert_eq!(
        build_destination_url("https://x.test/?tag=a&tag=b&keep=1", Some("tag=c")),
        "https://x.test/?keep=1&tag=c"
    );
}

#[test]
fn compares_keys_url_decoded() {
    assert_eq!(
        build_destination_url(
            "https://x.test/?utm%5Fsource=a&a+b=1&bad=%zz",
            Some("utm_source=b&a%20b=2")
        ),
        "https://x.test/?bad=%zz&utm_source=b&a%20b=2"
    );
}
