use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};
use regex::Regex;
use reqwest::Client;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::models::location::{countries, provinces, regencies, regency_types};

pub mod sync_all;
pub mod sync_provinces;
pub mod sync_regencies;
pub mod sync_sub_districts;
pub mod sync_villages;

pub const BASE_URL: &str = "https://www.nomor.net/_kodepos.php";
pub const PROVINCE_URL: &str = "https://www.nomor.net/_kodepos.php?_i=provinsi-kodepos&daerah=&jobs=&perhal=60&urut=&asc=000011111&sby=000000";
const USER_AGENT: &str = "Mozilla/5.0 (compatible; xsia_xarx-location-sync/1.0)";
const PAGE_SIZE: usize = 1000;
const MAX_RETRIES: usize = 3;

static RE_ROW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<tr[^>]*(?:bgcolor="?#ccffff"?|class="?cstr"?)[^>]*>(.*?)</tr>"#)
        .expect("valid row regex")
});
static RE_TD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<td[^>]*>(.*?)</td>").expect("valid td regex"));
static RE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").expect("valid tag regex"));
static RE_TPAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<a[^>]+href="[^"]*kk=(\d+)[^"]*"[^>]*class="?tpage"?[^>]*>"#)
        .expect("valid tpage regex")
});
static RE_TPAGE_ALT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<a[^>]+class="?tpage"?[^>]*href="[^"]*kk=(\d+)[^"]*"[^>]*>"#)
        .expect("valid tpage alt regex")
});
static RE_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^)]*\)").expect("valid paren regex"));
static RE_NUM_ENTITY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&#(x?[0-9a-fA-F]+);").expect("valid entity regex"));

#[derive(Clone, Debug, Default)]
pub struct SyncOptions {
    pub dry_run: bool,
    pub province: Option<String>,
}

impl SyncOptions {
    pub fn parse(args: &[String]) -> Self {
        let mut dry_run = false;
        let mut province = None;
        let mut i = 0;
        while i < args.len() {
            let arg = &args[i];
            if arg == "--dry-run" || arg == "-n" {
                dry_run = true;
            } else if let Some(val) = arg.strip_prefix("--province=") {
                let v = val.trim();
                if !v.is_empty() {
                    province = Some(v.to_string());
                }
            } else if arg == "--province" && i + 1 < args.len() {
                i += 1;
                let v = args[i].trim();
                if !v.is_empty() {
                    province = Some(v.to_string());
                }
            }
            i += 1;
        }
        Self { dry_run, province }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncStats {
    pub fetched: usize,
    pub inserted: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub duplicates_prevented: usize,
    pub skipped: usize,
}

impl SyncStats {
    pub fn add(&mut self, other: &SyncStats) {
        self.fetched += other.fetched;
        self.inserted += other.inserted;
        self.updated += other.updated;
        self.unchanged += other.unchanged;
        self.duplicates_prevented += other.duplicates_prevented;
        self.skipped += other.skipped;
    }

    pub fn print_summary(&self, label: &str, dry_run: bool) {
        println!(
            "\n==> {label} sync {}:",
            if dry_run {
                "preview finished (nothing written)"
            } else {
                "completed"
            }
        );
        println!("    Fetched:              {}", self.fetched);
        println!("    Inserted:             {}", self.inserted);
        println!("    Updated:              {}", self.updated);
        println!("    Unchanged:            {}", self.unchanged);
        println!("    Duplicates prevented: {}", self.duplicates_prevented);
        println!("    Skipped:              {}", self.skipped);
    }

    pub fn to_json(&self, dry_run: bool) -> Value {
        json!({
            "dry_run": dry_run,
            "fetched": self.fetched,
            "inserted": self.inserted,
            "updated": self.updated,
            "unchanged": self.unchanged,
            "duplicates_prevented": self.duplicates_prevented,
            "skipped": self.skipped,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteProvince {
    pub name: String,
    pub state_ministry_full_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRegency {
    pub type_label: String,
    pub name: String,
    pub postal_range: Option<String>,
    pub state_ministry_full_code: Option<String>,
    pub province_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteSubDistrict {
    pub name: String,
    pub postal_code: Option<String>,
    pub state_ministry_full_code: Option<String>,
    pub regency_type_label: String,
    pub regency_name: String,
    pub province_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteVillage {
    pub postal_code: String,
    pub name: String,
    pub state_ministry_code: Option<String>,
    pub sub_district_name: String,
    pub regency_type_label: String,
    pub regency_name: String,
    pub province_name: String,
}

pub fn make_client() -> Result<Client, Box<dyn std::error::Error>> {
    Ok(Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?)
}

pub async fn fetch_html(client: &Client, url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut last_err = None;
    for attempt in 1..=MAX_RETRIES {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => return Ok(resp.text().await?),
            Ok(resp) => {
                let status = resp.status();
                last_err = Some(format!("HTTP {status} for {url}"));
                if status.is_client_error() && status.as_u16() != 429 {
                    break;
                }
            }
            Err(err) => {
                last_err = Some(format!("{err} for {url}"));
            }
        }
        if attempt < MAX_RETRIES {
            tokio::time::sleep(Duration::from_millis(500 * attempt as u64)).await;
        }
    }
    Err(last_err.unwrap_or_else(|| format!("Failed to fetch {url}")).into())
}

pub fn decode_html_entities(input: &str) -> String {
    let replaced = input
        .replace("&nbsp;", " ")
        .replace('\u{00a0}', " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'");
    RE_NUM_ENTITY
        .replace_all(&replaced, |caps: &regex::Captures<'_>| {
            let raw = &caps[1];
            let code = if let Some(hex) = raw.strip_prefix('x').or_else(|| raw.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).ok()
            } else {
                raw.parse::<u32>().ok()
            };
            code.and_then(char::from_u32)
                .map(|c| c.to_string())
                .unwrap_or_else(|| caps[0].to_string())
        })
        .into_owned()
}

pub fn clean_cell(raw: &str) -> String {
    let no_tags = RE_TAG.replace_all(raw, " ");
    let decoded = decode_html_entities(&no_tags);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn extract_cells(row_html: &str) -> Vec<String> {
    RE_TD
        .captures_iter(row_html)
        .map(|c| clean_cell(&c[1]))
        .collect()
}

pub fn extract_max_page(html: &str) -> usize {
    let mut max_page = 1usize;
    for caps in RE_TPAGE.captures_iter(html).chain(RE_TPAGE_ALT.captures_iter(html)) {
        if let Ok(p) = caps[1].parse::<usize>() {
            max_page = max_page.max(p);
        }
    }
    max_page
}

pub fn optional_field(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s == "-" {
        None
    } else {
        Some(s.to_string())
    }
}

pub fn strip_dots(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

pub fn ministry_parent_code(code: &str) -> Option<String> {
    let (parent, _) = code.rsplit_once('.')?;
    let p = parent.trim();
    if p.is_empty() {
        None
    } else {
        Some(p.to_string())
    }
}

pub fn normalize_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_space = true;
    for ch in name.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    out.trim_end().to_string()
}

pub fn strip_parenthetical(name: &str) -> String {
    normalize_key(&RE_PAREN.replace_all(name, " "))
}

pub fn slugify_with(name: &str, sep: char) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_sep = true;
    for ch in name.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            prev_sep = false;
        } else if !prev_sep {
            out.push(sep);
            prev_sep = true;
        }
    }
    out.trim_end_matches(sep).to_string()
}

pub fn slugify_snake(name: &str) -> String {
    slugify_with(name, '_')
}

pub fn slugify_kebab(name: &str) -> String {
    slugify_with(name, '-')
}

pub fn is_city_label(label: &str) -> bool {
    let lower = label.trim().to_lowercase();
    lower.starts_with("kota")
}

pub fn canonical_province_alias(name: &str) -> String {
    let stripped = strip_parenthetical(name);
    match stripped.as_str() {
        "nanggroe aceh darussalam" => "aceh".to_string(),
        "bangka belitung" => "kepulauan bangka belitung".to_string(),
        "daerah istimewa yogyakarta" => "di yogyakarta".to_string(),
        "daerah khusus ibukota jakarta" => "dki jakarta".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_provinces_html(html: &str) -> Vec<RemoteProvince> {
    RE_ROW
        .captures_iter(html)
        .filter_map(|cap| {
            let tds = extract_cells(&cap[1]);
            if tds.len() < 12 {
                return None;
            }
            let name = tds[1].trim();
            let code = tds[11].trim();
            if name.is_empty() || code.is_empty() || !code.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some(RemoteProvince {
                name: name.to_string(),
                state_ministry_full_code: code.to_string(),
            })
        })
        .collect()
}

pub fn parse_regencies_html(html: &str) -> Vec<RemoteRegency> {
    RE_ROW
        .captures_iter(html)
        .filter_map(|cap| {
            let tds = extract_cells(&cap[1]);
            if tds.len() < 10 {
                return None;
            }
            let name = tds[2].trim();
            let province_name = tds[9].trim();
            if name.is_empty() || province_name.is_empty() {
                return None;
            }
            Some(RemoteRegency {
                type_label: tds[1].trim().to_string(),
                name: name.to_string(),
                postal_range: optional_field(&tds[4]),
                state_ministry_full_code: optional_field(&tds[8]),
                province_name: province_name.to_string(),
            })
        })
        .collect()
}

pub fn parse_sub_districts_html(html: &str) -> Vec<RemoteSubDistrict> {
    RE_ROW
        .captures_iter(html)
        .filter_map(|cap| {
            let tds = extract_cells(&cap[1]);
            if tds.len() < 9 {
                return None;
            }
            let name = tds[1].trim();
            let regency_name = tds[7].trim();
            let province_name = tds[8].trim();
            if name.is_empty() || regency_name.is_empty() || province_name.is_empty() {
                return None;
            }
            Some(RemoteSubDistrict {
                name: name.to_string(),
                postal_code: optional_field(&tds[2]),
                state_ministry_full_code: optional_field(&tds[5]),
                regency_type_label: tds[6].trim().to_string(),
                regency_name: regency_name.to_string(),
                province_name: province_name.to_string(),
            })
        })
        .collect()
}

pub fn parse_villages_html(html: &str) -> Vec<RemoteVillage> {
    RE_ROW
        .captures_iter(html)
        .filter_map(|cap| {
            let tds = extract_cells(&cap[1]);
            if tds.len() < 8 {
                return None;
            }
            let name = tds[2].trim();
            let sub_district_name = tds[4].trim();
            let regency_name = tds[6].trim();
            let province_name = tds[7].trim();
            if name.is_empty()
                || sub_district_name.is_empty()
                || regency_name.is_empty()
                || province_name.is_empty()
            {
                return None;
            }
            Some(RemoteVillage {
                postal_code: tds[1].trim().to_string(),
                name: name.to_string(),
                state_ministry_code: optional_field(&tds[3]),
                sub_district_name: sub_district_name.to_string(),
                regency_type_label: tds[5].trim().to_string(),
                regency_name: regency_name.to_string(),
                province_name: province_name.to_string(),
            })
        })
        .collect()
}

fn page_url(endpoint: &str, daerah: &str, jobs: &str, page: usize, extra: &str) -> String {
    let encoded_jobs = urlencoding::encode(jobs);
    if page <= 1 {
        format!(
            "{BASE_URL}?_i={endpoint}&sby=000000&daerah={daerah}&jobs={encoded_jobs}&perhal={PAGE_SIZE}{extra}"
        )
    } else {
        let no1 = (page - 2) * PAGE_SIZE + 1;
        let no2 = (page - 1) * PAGE_SIZE;
        format!(
            "{BASE_URL}?_i={endpoint}&daerah={daerah}&jobs={encoded_jobs}&perhal={PAGE_SIZE}&urut=&sby=000000&no1={no1}&no2={no2}&kk={page}{extra}"
        )
    }
}

pub async fn fetch_provinces(client: &Client) -> Result<Vec<RemoteProvince>, Box<dyn std::error::Error>> {
    let html = fetch_html(client, PROVINCE_URL).await?;
    Ok(parse_provinces_html(&html))
}

pub async fn fetch_regencies(
    client: &Client,
    province_filter: Option<&str>,
) -> Result<Vec<RemoteRegency>, Box<dyn std::error::Error>> {
    let (daerah, jobs) = match province_filter {
        Some(p) => ("Provinsi", p),
        None => ("", ""),
    };
    let first_url = page_url("kota-kodepos", daerah, jobs, 1, "");
    let first_html = fetch_html(client, &first_url).await?;
    let max_page = extract_max_page(&first_html);
    let mut rows = parse_regencies_html(&first_html);
    for page in 2..=max_page {
        let url = page_url("kota-kodepos", daerah, jobs, page, "");
        let html = fetch_html(client, &url).await?;
        rows.extend(parse_regencies_html(&html));
    }
    Ok(rows)
}

pub async fn fetch_sub_districts_for_province(
    client: &Client,
    province_name: &str,
) -> Result<Vec<RemoteSubDistrict>, Box<dyn std::error::Error>> {
    let first_url = page_url("kecamatan-kodepos", "Provinsi", province_name, 1, "");
    let first_html = fetch_html(client, &first_url).await?;
    let max_page = extract_max_page(&first_html);
    let mut rows = parse_sub_districts_html(&first_html);
    for page in 2..=max_page {
        let url = page_url("kecamatan-kodepos", "Provinsi", province_name, page, "");
        let html = fetch_html(client, &url).await?;
        rows.extend(parse_sub_districts_html(&html));
    }
    Ok(rows)
}

pub async fn fetch_villages_for_province<F>(
    client: &Client,
    province_name: &str,
    mut on_page: F,
) -> Result<Vec<RemoteVillage>, Box<dyn std::error::Error>>
where
    F: FnMut(usize, usize),
{
    let first_url = page_url("desa-kodepos", "Provinsi", province_name, 1, "&asc=000101");
    let first_html = fetch_html(client, &first_url).await?;
    let max_page = extract_max_page(&first_html);
    let mut rows = parse_villages_html(&first_html);
    on_page(1, max_page);
    for page in 2..=max_page {
        let url = page_url("desa-kodepos", "Provinsi", province_name, page, "&asc=000101");
        let html = fetch_html(client, &url).await?;
        rows.extend(parse_villages_html(&html));
        on_page(page, max_page);
    }
    Ok(rows)
}

pub fn progress_bar(len: u64, prefix: &str) -> ProgressBar {
    let pb = ProgressBar::new(len);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({percent}%) {msg}")
            .unwrap_or_else(|_| ProgressStyle::default_bar())
            .progress_chars("#>-"),
    );
    pb.set_message(prefix.to_string());
    pb
}

pub fn spinner(msg: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap_or_else(|_| ProgressStyle::default_spinner()),
    );
    pb.set_message(msg.to_string());
    pb.enable_steady_tick(Duration::from_millis(120));
    pb
}

pub fn filter_provinces(
    provinces: Vec<RemoteProvince>,
    filter: Option<&str>,
) -> Vec<RemoteProvince> {
    let Some(raw) = filter else {
        return provinces;
    };
    let key = canonical_province_alias(raw);
    provinces
        .into_iter()
        .filter(|p| {
            canonical_province_alias(&p.name) == key
                || normalize_key(&p.name) == normalize_key(raw)
                || p.state_ministry_full_code == raw.trim()
        })
        .collect()
}

pub async fn resolve_indonesia_country_id(
    db: &DatabaseConnection,
) -> Result<Option<Uuid>, Box<dyn std::error::Error>> {
    let rows = countries::Entity::find()
        .filter(countries::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .find(|c| {
            c.alpha2_code.eq_ignore_ascii_case("IDN")
                || c.code.eq_ignore_ascii_case("ID")
                || c.name.eq_ignore_ascii_case("INDONESIA")
        })
        .map(|c| c.id))
}

#[derive(Clone, Copy, Debug)]
pub struct RegencyTypeIds {
    pub kabupaten_id: Uuid,
    pub kota_id: Uuid,
}

impl RegencyTypeIds {
    pub fn for_label(&self, label: &str) -> Uuid {
        if is_city_label(label) {
            self.kota_id
        } else {
            self.kabupaten_id
        }
    }
}

pub async fn resolve_regency_type_ids(
    db: &DatabaseConnection,
) -> Result<RegencyTypeIds, Box<dyn std::error::Error>> {
    let rows = regency_types::Entity::find()
        .filter(regency_types::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let kabupaten_id = rows
        .iter()
        .find(|r| r.name.to_lowercase().contains("kab") || r.alphabet_code == "B")
        .map(|r| r.id)
        .ok_or("Missing 'Kabupaten' row in location.regency_types")?;
    let kota_id = rows
        .iter()
        .find(|r| r.name.to_lowercase().contains("kota") || r.alphabet_code == "A")
        .map(|r| r.id)
        .ok_or("Missing 'Kotamadya'/'Kota' row in location.regency_types")?;
    Ok(RegencyTypeIds {
        kabupaten_id,
        kota_id,
    })
}

/// Indexes existing non-deleted provinces by canonical name and unambiguous ministry code.
/// Note: nomor.net reports `92` for both Papua Barat and Papua Barat Daya, so duplicate
/// ministry codes are intentionally excluded from `by_unique_code`.
pub struct ProvinceIndex {
    pub by_alias: HashMap<String, provinces::Model>,
    pub by_norm_name: HashMap<String, provinces::Model>,
    pub by_unique_code: HashMap<String, provinces::Model>,
}

impl ProvinceIndex {
    pub fn build(rows: Vec<provinces::Model>) -> Self {
        let mut by_alias = HashMap::new();
        let mut by_norm_name = HashMap::new();
        let mut code_counts: HashMap<String, usize> = HashMap::new();
        for row in &rows {
            if let Some(code) = row.state_ministry_full_code.as_deref() {
                let c = code.trim();
                if !c.is_empty() {
                    *code_counts.entry(c.to_string()).or_insert(0) += 1;
                }
            }
        }
        let mut by_unique_code = HashMap::new();
        for row in rows {
            if let Some(name) = row.name.as_deref() {
                by_norm_name.entry(normalize_key(name)).or_insert_with(|| row.clone());
                by_alias
                    .entry(canonical_province_alias(name))
                    .or_insert_with(|| row.clone());
            }
            if let Some(mname) = row.state_ministry_name.as_deref() {
                by_norm_name
                    .entry(normalize_key(mname))
                    .or_insert_with(|| row.clone());
                by_alias
                    .entry(canonical_province_alias(mname))
                    .or_insert_with(|| row.clone());
            }
            if let Some(code) = row.state_ministry_full_code.as_deref() {
                let c = code.trim();
                if code_counts.get(c) == Some(&1) {
                    by_unique_code.insert(c.to_string(), row);
                }
            }
        }
        Self {
            by_alias,
            by_norm_name,
            by_unique_code,
        }
    }

    pub fn resolve(&self, name: &str, ministry_code: Option<&str>) -> Option<&provinces::Model> {
        let norm = normalize_key(name);
        if let Some(m) = self.by_norm_name.get(&norm) {
            return Some(m);
        }
        let alias = canonical_province_alias(name);
        if let Some(m) = self.by_alias.get(&alias) {
            return Some(m);
        }
        if let Some(code) = ministry_code {
            let c = code.trim();
            if !c.is_empty() {
                return self.by_unique_code.get(c);
            }
        }
        None
    }
}

/// Indexes existing non-deleted regencies by ministry code, stripped code, and parent+type+name.
pub struct RegencyIndex {
    pub by_ministry_code: HashMap<String, regencies::Model>,
    pub by_code: HashMap<String, regencies::Model>,
    pub by_prov_type_name: HashMap<(Uuid, Uuid, String), regencies::Model>,
    pub by_prov_name_unique: HashMap<(Uuid, String), regencies::Model>,
}

impl RegencyIndex {
    pub fn build(rows: Vec<regencies::Model>) -> Self {
        let mut by_ministry_code = HashMap::new();
        let mut by_code = HashMap::new();
        let mut by_prov_type_name = HashMap::new();
        let mut prov_name_counts: HashMap<(Uuid, String), usize> = HashMap::new();
        for row in &rows {
            if let Some(name) = row.name.as_deref() {
                *prov_name_counts
                    .entry((row.province_id, normalize_key(name)))
                    .or_insert(0) += 1;
            }
        }
        let mut by_prov_name_unique = HashMap::new();
        for row in rows {
            if let Some(mc) = row.state_ministry_full_code.as_deref() {
                let c = mc.trim();
                if !c.is_empty() {
                    by_ministry_code.entry(c.to_string()).or_insert_with(|| row.clone());
                }
            }
            if let Some(code) = row.code.as_deref() {
                let c = strip_dots(code);
                if !c.is_empty() {
                    by_code.entry(c).or_insert_with(|| row.clone());
                }
            }
            if let Some(name) = row.name.as_deref() {
                let key = normalize_key(name);
                let stripped = strip_parenthetical(name);
                by_prov_type_name
                    .entry((row.province_id, row.regency_type_id, key.clone()))
                    .or_insert_with(|| row.clone());
                if !stripped.is_empty() && stripped != key {
                    by_prov_type_name
                        .entry((row.province_id, row.regency_type_id, stripped))
                        .or_insert_with(|| row.clone());
                }
                if prov_name_counts.get(&(row.province_id, key.clone())) == Some(&1) {
                    by_prov_name_unique.insert((row.province_id, key), row);
                }
            }
        }
        Self {
            by_ministry_code,
            by_code,
            by_prov_type_name,
            by_prov_name_unique,
        }
    }

    pub fn resolve(
        &self,
        province_id: Uuid,
        regency_type_id: Uuid,
        name: &str,
        ministry_code: Option<&str>,
    ) -> Option<&regencies::Model> {
        if let Some(mc) = ministry_code {
            let c = mc.trim();
            if let Some(m) = self.by_ministry_code.get(c) {
                return Some(m);
            }
            let stripped = strip_dots(c);
            if !stripped.is_empty() {
                if let Some(m) = self.by_code.get(&stripped) {
                    return Some(m);
                }
            }
        }
        let key = normalize_key(name);
        if let Some(m) = self
            .by_prov_type_name
            .get(&(province_id, regency_type_id, key.clone()))
        {
            return Some(m);
        }
        let stripped = strip_parenthetical(name);
        if !stripped.is_empty() && stripped != key {
            if let Some(m) = self
                .by_prov_type_name
                .get(&(province_id, regency_type_id, stripped))
            {
                return Some(m);
            }
        }
        self.by_prov_name_unique.get(&(province_id, key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_provinces_table() {
        let html = r##"
        <table>
        <tr bgcolor="#ccffff" align="center" height=30><td>1</td><td align="left"><a href="x">Aceh (NAD)</a></td><td><b>2</b></td><td>23 xxx</td><td>23111 - 24794</td><td>23</td><td>5</td><td>18</td><td>290</td><td>6.500</td><td>363</td><td>11</td></tr>
        <tr bgcolor="#ccffff" align="center" height=30><td>26</td><td align="left"><a href="x">Papua Barat Daya</a></td><td><b>9</b></td><td>98 xxx</td><td>98211 - 98495</td><td>6</td><td>1</td><td>5</td><td>132</td><td>1.013</td><td>2.982</td><td>92</td></tr>
        </table>"##;
        let rows = parse_provinces_html(html);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Aceh (NAD)");
        assert_eq!(rows[0].state_ministry_full_code, "11");
        assert_eq!(rows[1].name, "Papua Barat Daya");
        assert_eq!(rows[1].state_ministry_full_code, "92");
    }

    #[test]
    fn parses_regencies_table_for_both_row_styles() {
        let html = r##"
        <table>
        <tr class="cstr"><td>1</td><td>Kab.</td><td align="left"><a>Badung</a></td><td>803 xx</td><td><a>80351</a> - <a>80363</a></td><td>6</td><td>62</td><td>1</td><td><b>51.03</b></td><td>Bali</td></tr>
        <tr bgcolor="#ccffff"><td>2</td><td>Kota</td><td align="left"><a>Sorong</a></td><td>9841 x</td><td>98410&nbsp;-&nbsp;98419</td><td>10</td><td>41</td><td>25</td><td><b>92.71</b></td><td>Papua Barat Daya</td></tr>
        </table>"##;
        let rows = parse_regencies_html(html);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].type_label, "Kab.");
        assert_eq!(rows[0].postal_range.as_deref(), Some("80351 - 80363"));
        assert_eq!(rows[0].state_ministry_full_code.as_deref(), Some("51.03"));
        assert_eq!(rows[1].type_label, "Kota");
        assert_eq!(rows[1].postal_range.as_deref(), Some("98410 - 98419"));
        assert_eq!(rows[1].province_name, "Papua Barat Daya");
    }

    #[test]
    fn parses_sub_districts_and_villages_with_entities() {
        let sub_html = r##"<tr bgcolor="#ccffff"><td>1</td><td><a>Abang</a></td><td>80852</td><td>14</td><td>-</td><td><a>51.07.05</a></td><td>Kab.</td><td>Karangasem</td><td>Bali</td></tr>"##;
        let subs = parse_sub_districts_html(sub_html);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].state_ministry_full_code.as_deref(), Some("51.07.05"));

        let vil_html = r##"<tr bgcolor="#ccffff"><td>1</td><td>80571</td><td><a>Jum&#039;at (Jumat)</a></td><td><a>51.04.05.2004</a></td><td><a>Ubud</a></td><td>Kabupaten</td><td><a>Gianyar</a></td><td><a>Bali</a></td></tr>"##;
        let vils = parse_villages_html(vil_html);
        assert_eq!(vils.len(), 1);
        assert_eq!(vils[0].name, "Jum'at (Jumat)");
        assert_eq!(vils[0].state_ministry_code.as_deref(), Some("51.04.05.2004"));
        assert_eq!(ministry_parent_code("51.04.05.2004").as_deref(), Some("51.04.05"));
    }

    #[test]
    fn extracts_max_page_from_pagination_links() {
        let html = r#"<a href="https://www.nomor.net/_kodepos.php?_i=desa-kodepos&kk=2" class="tpage">2</a>
        <a href="https://www.nomor.net/_kodepos.php?_i=desa-kodepos&no1=7001&no2=8000&kk=9" class="tpage">9</a>"#;
        assert_eq!(extract_max_page(html), 9);
        assert_eq!(extract_max_page("<table></table>"), 1);
    }

    #[test]
    fn province_index_does_not_collide_duplicate_code_92() {
        let make = |id, name: &str, code: &str| provinces::Model {
            id,
            code: None,
            name: Some(name.to_string()),
            dikti_code: None,
            epsbed_code: None,
            slug: None,
            description: None,
            alt_slug: None,
            state_ministry_code: None,
            state_ministry_full_code: Some(code.to_string()),
            state_post_department_code: None,
            state_ministry_name: None,
            dikti_name: None,
            validation_code: None,
            latitude: None,
            longitude: None,
            zoom: None,
            country_id: None,
            created_at: None,
            updated_at: None,
            sync_at: None,
            deleted_at: None,
            created_by: None,
            updated_by: None,
        };
        let pb_id = Uuid::now_v7();
        let pbd_id = Uuid::now_v7();
        let idx = ProvinceIndex::build(vec![
            make(pb_id, "Papua Barat", "92"),
            make(pbd_id, "Papua Barat Daya", "92"),
        ]);
        assert_eq!(idx.resolve("Papua Barat", Some("92")).unwrap().id, pb_id);
        assert_eq!(idx.resolve("Papua Barat Daya", Some("92")).unwrap().id, pbd_id);
        assert!(idx.resolve("Unknown Province", Some("92")).is_none());
    }
}
