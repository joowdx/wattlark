//! 020 US5: the browser tab's pictures are in the server's image. The mark itself is compared in
//! `resources/js/__tests__/wattlark-mark.test.tsx` and looked at in `browser_highlight`.

const PAGE: &str = include_str!("../resources/views/app.html");
const DOCKERFILE: &str = include_str!("../Dockerfile");

/// `source` is a file or a pattern with one `*`, as `COPY` takes it.
fn copies(source: &str, file: &str) -> bool {
    match source.split_once('*') {
        Some((start, end)) => file.starts_with(start) && file.ends_with(end),
        None => source == file,
    }
}

#[test]
fn f020_as5_2_the_servers_image_has_the_tabs_pictures() {
    let (_, image) = DOCKERFILE.rsplit_once("\nFROM ").expect("a last stage");
    let sources: Vec<&str> = image
        .lines()
        .filter_map(|line| line.strip_prefix("COPY public/"))
        .flat_map(str::split_whitespace)
        .map(|source| source.trim_start_matches("public/"))
        .collect();
    let pictures: Vec<&str> = PAGE
        .split("<link rel=\"icon\" href=\"/")
        .skip(1)
        .filter_map(|link| link.split('"').next())
        .collect();

    assert_eq!(pictures, ["favicon.ico", "favicon.svg"]);
    for picture in pictures {
        assert!(
            sources.iter().any(|source| copies(source, picture)),
            "{picture} is not copied: {sources:?}"
        );
    }
}
