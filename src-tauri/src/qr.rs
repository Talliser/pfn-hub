use crate::models::QrPayload;
use qrcode::render::svg;
use qrcode::QrCode;

pub fn build_lan_qr(target_url: &str, fallback_port: Option<u16>) -> Result<QrPayload, String> {
    let lan_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());

    let lan_url = rewrite_url_for_lan(target_url, &lan_ip, fallback_port);
    let code = QrCode::new(lan_url.as_bytes()).map_err(|e| format!("QR encoding failed: {e}"))?;
    let svg_xml = code
        .render()
        .min_dimensions(180, 180)
        .quiet_zone(true)
        .dark_color(svg::Color("#111318"))
        .light_color(svg::Color("#ffffff"))
        .build();

    Ok(QrPayload {
        url: lan_url,
        lan_ip,
        svg: svg_xml,
    })
}

fn rewrite_url_for_lan(raw_url: &str, lan_ip: &str, fallback_port: Option<u16>) -> String {
    if let Ok(mut parsed) = url::Url::parse(raw_url) {
        let host = parsed.host_str().unwrap_or("");
        if matches!(host, "127.0.0.1" | "localhost" | "0.0.0.0" | "::1") {
            let _ = parsed.set_host(Some(lan_ip));
        }
        return parsed.to_string();
    }
    let port = fallback_port.unwrap_or(3000);
    format!("http://{lan_ip}:{port}/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_loopback_to_lan_ip() {
        let out = rewrite_url_for_lan("http://127.0.0.1:5173/dashboard", "192.168.1.42", None);
        assert_eq!(out, "http://192.168.1.42:5173/dashboard");
    }

    #[test]
    fn generates_svg_markup() {
        let qr = build_lan_qr("http://127.0.0.1:3000/", Some(3000)).expect("qr");
        assert!(qr.svg.contains("<svg"));
        assert!(qr.url.contains(":3000"));
    }
}
