//! Platform recognition for URL imports. yt-dlp remains the only download engine.

/// Stable platform identifiers exposed by the URL probe API.
///
/// Detection prefers the canonical URL host and falls back to yt-dlp's extractor name.
/// Short-link hosts are included because yt-dlp may report them before resolving redirects.
pub fn detect(url: Option<&str>, extractor: Option<&str>) -> &'static str {
    if let Some(host) = url
        .and_then(|value| reqwest::Url::parse(value).ok())
        .and_then(|parsed| parsed.host_str().map(str::to_ascii_lowercase))
    {
        let platform = if host_is(&host, &["bilibili.com", "bilibili.tv", "b23.tv"]) {
            Some("bilibili")
        } else if host_is(&host, &["douyin.com", "iesdouyin.com"]) {
            Some("douyin")
        } else if host_is(&host, &["xiaohongshu.com", "xhslink.com"]) {
            Some("xiaohongshu")
        } else if host_is(&host, &["iqiyi.com", "iq.com"]) {
            Some("iqiyi")
        } else if host_is(&host, &["youku.com"]) {
            Some("youku")
        } else {
            None
        };
        if let Some(platform) = platform {
            return platform;
        }
    }

    let key = extractor.unwrap_or_default().to_ascii_lowercase();
    if key.contains("bilibili") { "bilibili" }
    else if key.contains("douyin") { "douyin" }
    else if key.contains("xiaohongshu") || key.contains("xiao hong shu") { "xiaohongshu" }
    else if key.contains("iqiyi") || key == "iq" { "iqiyi" }
    else if key.contains("youku") { "youku" }
    else { "other" }
}

fn host_is(host: &str, domains: &[&str]) -> bool {
    domains.iter().any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

#[cfg(test)]
mod tests {
    use super::detect;

    #[test]
    fn recognizes_supported_platform_domains_and_short_links() {
        let cases = [
            ("https://www.bilibili.com/video/BV123", "bilibili"),
            ("https://b23.tv/abc123", "bilibili"),
            ("https://v.douyin.com/abc123/", "douyin"),
            ("https://www.iesdouyin.com/share/video/123", "douyin"),
            ("https://www.xiaohongshu.com/explore/123", "xiaohongshu"),
            ("https://xhslink.com/a/abc", "xiaohongshu"),
            ("https://www.iqiyi.com/v_123.html", "iqiyi"),
            ("https://www.iq.com/play/123", "iqiyi"),
            ("https://v.youku.com/v_show/id_123.html", "youku"),
        ];
        for (url, expected) in cases {
            assert_eq!(detect(Some(url), None), expected, "{url}");
        }
    }

    #[test]
    fn falls_back_to_extractor_and_rejects_lookalike_hosts() {
        assert_eq!(detect(Some("https://example.com/video"), Some("XiaoHongShu")), "xiaohongshu");
        assert_eq!(detect(Some("https://notbilibili.com/video"), None), "other");
        assert_eq!(detect(Some("https://bilibili.com.attacker.example/video"), None), "other");
        assert_eq!(detect(None, Some("Iqiyi")), "iqiyi");
        assert_eq!(detect(None, Some("Youtube")), "other");
    }
}
