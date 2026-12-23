mod cli;
mod curl;
mod http;
mod vcard;

use crate::cli::EnvError;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

struct Response {
    status: u16,
    body: String,
}

fn empty_response(status: u16) -> Response {
    Response {
        status,
        body: String::new(),
    }
}

fn main() {
    let resp = handler();
    let mut out = std::io::stdout().lock();

    write!(
        out,
        "Status: {}\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{}",
        resp.status, resp.body
    )
    .and_then(|()| out.flush())
    .unwrap();
}

/// Parses (--|YYYY)MMDD into (month, day, year), with year -1 if unknown.
fn parse_birthday(s: &str) -> Option<(u8, u8, i16)> {
    let (year, md) = match s.strip_prefix("--") {
        Some(md) => (-1, md),
        None if s.len() > 4 && s.is_char_boundary(4) => {
            let (y, md) = s.split_at(4);
            if !y.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (y.parse::<i16>().unwrap_or(-1), md)
        }
        None => return None,
    };

    if md.len() != 4 || !md.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }

    Some((md[..2].parse().ok()?, md[2..].parse().ok()?, year))
}

fn handler() -> Response {
    let url = match cli::require_noempty_utf8_env("BIRTHCAL_CARDS") {
        Err(err) => {
            eprintln!("{}", err);
            return empty_response(500);
        }
        Ok(url) => url,
    };

    let srch = match cli::require_noempty_utf8_env("BIRTHCAL_SEARCH") {
        Err(err) => match err.err {
            EnvError::Missing => None,
            _ => {
                eprintln!("{}", err);
                return empty_response(500);
            }
        },
        Ok(url) => Some(url),
    };

    let data = match http::get(&url) {
        Err(err) => {
            eprintln!("GET {}: {}", url, err);
            return empty_response(502);
        }
        Ok(data) => String::from_utf8_lossy(&data).into_owned(),
    };

    let mut urls_by_mdy_name = BTreeMap::new();
    let mut urls_by_name = BTreeMap::new();

    for mut vcard in vcard::parse(&data) {
        let name = match vcard.remove("FN") {
            None => continue,
            Some(name) => name,
        };

        let label = vcard.remove("LABEL");
        let url = vcard.remove("URL");

        match vcard.remove("BDAY") {
            None => {
                urls_by_name.insert(name, (url, label));
            }
            Some(birthday) => match parse_birthday(&birthday) {
                None => {
                    eprintln!("{} is not like (--|YYYY)MMDD", birthday);
                    return empty_response(502);
                }
                Some((month, day, year)) => {
                    urls_by_mdy_name.insert((month, day, year, name), (url, label));
                }
            },
        }
    }

    let mut html = String::from(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>@media (prefers-color-scheme: dark) { html { filter: invert(1); } }</style></head><body><table>",
    );

    for ((month, day, year, name), (url, label)) in urls_by_mdy_name {
        html.push_str("<tr><td>");
        if year < 0 {
            let _ = write!(html, "????-{:02}-{:02}", month, day);
        } else {
            let _ = write!(html, "{}-{:02}-{:02}", year, month, day);
        }
        html.push_str("</td>");
        name_cell(&mut html, &name, url, &srch);
        label_cell(&mut html, label);
        html.push_str("</tr>");
    }

    for (name, (url, label)) in urls_by_name {
        html.push_str("<tr><td>?</td>");
        name_cell(&mut html, &name, url, &srch);
        label_cell(&mut html, label);
        html.push_str("</tr>");
    }

    html.push_str("</table></body></html>");

    Response {
        status: 200,
        body: html,
    }
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());

    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }

    out
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());

    for b in s.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{:02X}", b);
        }
    }

    out
}

fn label_cell(html: &mut String, label: Option<String>) {
    html.push_str("<td>");
    if let Some(label) = label {
        let _ = write!(
            html,
            "<input type=\"text\" value=\"{}\" readonly=\"\">",
            escape_html(&label)
        );
    }
    html.push_str("</td>");
}

fn name_cell(html: &mut String, name: &str, url: Option<String>, srch: &Option<String>) {
    html.push_str("<td>");

    let href = match url {
        Some(url) => Some(url),
        None => srch
            .as_ref()
            .map(|url| format!("{}{}", url, percent_encode(name))),
    };

    match href {
        Some(href) => {
            let _ = write!(
                html,
                "<a target=\"_blank\" href=\"{}\">{}</a>",
                escape_html(&href),
                escape_html(name)
            );
        }
        None => html.push_str(&escape_html(name)),
    }

    html.push_str("</td>");
}
