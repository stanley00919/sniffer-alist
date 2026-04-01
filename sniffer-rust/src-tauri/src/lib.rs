use serde::{Deserialize, Serialize};
use url::Url;
use regex::Regex;
use reqwest::header::{CONTENT_TYPE, REFERER};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MediaFile {
    pub url: String,
    pub filename: String,
    pub size: u64,
    pub domain: String,
    pub referer: String,
}

#[derive(Deserialize)]
struct AListResponse {
    code: i32,
    message: String,
    data: Option<AListData>,
}

#[derive(Deserialize)]
struct AListData {
    content: Option<Vec<AListItem>>,
    name: Option<String>,
    size: Option<u64>,
    is_dir: Option<bool>,
    raw_url: Option<String>,
    sign: Option<String>,
}

#[derive(Deserialize)]
struct AListItem {
    name: String,
    size: u64,
    is_dir: bool,
    raw_url: Option<String>,
    sign: Option<String>,
}

#[tauri::command]
pub async fn sniff_alist(url: String) -> Result<Vec<MediaFile>, String> {
    let parsed_url = Url::parse(&url).map_err(|e| e.to_string())?;
    let base_url = format!("{}://{}", parsed_url.scheme(), parsed_url.host_str().unwrap_or(""));
    let path = percent_encoding::percent_decode_str(parsed_url.path()).decode_utf8_lossy().to_string();
    
    let user_agent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36";
    let client = reqwest::Client::builder()
        .user_agent(user_agent)
        .cookie_store(true)
        .build()
        .map_err(|e| e.to_string())?;

    // Step 1: Visit page to get cookies
    client.get(&url).send().await.map_err(|e| e.to_string())?;

    let mut results = Vec::new();
    let media_regex = Regex::new(r"(?i)\.(mp3|mp4|wav|flac|ogg|m4a|avi|mkv|webm|mov|m3u8)").unwrap();

    // Step 2: Try api/fs/list
    let api_list_url = format!("{}/api/fs/list", base_url);
    let payload = serde_json::json!({ "path": path });
    
    let res = client.post(&api_list_url)
        .header(CONTENT_TYPE, "application/json")
        .header(REFERER, &url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let mut data: AListResponse = res.json().await.map_err(|e| e.to_string())?;
    
    let mut items = Vec::new();
    if data.code == 200 {
        if let Some(d) = data.data {
            if let Some(content) = d.content {
                items = content;
            }
        }
    } else {
        // Step 3: Try api/fs/get
        let api_get_url = format!("{}/api/fs/get", base_url);
        let res = client.post(&api_get_url)
            .header(CONTENT_TYPE, "application/json")
            .header(REFERER, &url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())?;
            
        data = res.json().await.map_err(|e| e.to_string())?;
        if data.code == 200 {
            if let Some(d) = data.data {
                items.push(AListItem {
                    name: d.name.unwrap_or_default(),
                    size: d.size.unwrap_or(0),
                    is_dir: d.is_dir.unwrap_or(false),
                    raw_url: d.raw_url,
                    sign: d.sign,
                });
            }
        }
    }

    for item in items {
        if item.is_dir { continue; }
        if media_regex.is_match(&item.name) {
            let dl_url = if let Some(raw) = item.raw_url {
                raw
            } else {
                let mut dl_base = path.clone();
                if dl_base.starts_with("/asmr/") {
                    dl_base = dl_base.replacen("/asmr/", "/", 1);
                }
                let sign = item.sign.unwrap_or_default();
                if path.ends_with(&item.name) {
                    let parent = path.rsplitn(2, '/').nth(1).unwrap_or("");
                    format!("{}/d/{}/{}?sign={}", base_url, parent.trim_matches('/'), urlencoding::encode(&item.name), sign)
                } else {
                    format!("{}/d/{}/{}?sign={}", base_url, dl_base.trim_matches('/'), urlencoding::encode(&item.name), sign)
                }
            };

            results.push(MediaFile {
                url: dl_url,
                filename: item.name,
                size: item.size,
                domain: parsed_url.host_str().unwrap_or("").to_string(),
                referer: url.clone(),
            });
        }
    }

    Ok(results)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![sniff_alist])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
