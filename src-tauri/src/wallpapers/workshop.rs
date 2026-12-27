//! Finds wallpapers for Wallpaper Engine in the Steam Workshop.
//!
//! The search of the Steam Web API needs a key of the user. So the numbers of
//! the results come from the public search page, and everything else from
//! `GetPublishedFileDetails`, which needs no key:
//! https://partner.steamgames.com/doc/webapi/ISteamRemoteStorage

use serde::{Deserialize, Serialize};
use windows::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::{HSTRING, PCWSTR, w},
};

use std::thread;

use super::{Page, Sort, http};
use crate::picture::MAX_ANIMATION_BYTES;

const SITE: &str = "The Steam Workshop";
const SEARCH: &str = "https://steamcommunity.com/workshop/browse/";
const DETAILS: &str =
    "https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/";
/// Where Steam keeps previews.
const PREVIEWS: &str = "https://images.steamusercontent.com/";
const WALLPAPER_ENGINE: u32 = 431960;
/// Leaves out presets and assets, and everything rated for adults.
const ALWAYS: [&str; 2] = ["Wallpaper", "Everyone"];
/// Wallpapers that are programs. This app does not offer to run those.
const PROGRAM: &str = "Application";

#[derive(Debug, Clone, Deserialize)]
pub struct Query {
    text: String,
    /// Tags of the Workshop: type, genre and resolution.
    tags: Vec<String>,
    sort: Sort,
    page: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    id: String,
    title: String,
    preview: Option<String>,
    tags: Vec<String>,
    subscriptions: u64,
}

#[derive(Deserialize)]
struct Answer {
    response: Details,
}

#[derive(Deserialize)]
struct Details {
    #[serde(default)]
    publishedfiledetails: Vec<Item>,
}

/// Most fields are missing for items that were removed.
#[derive(Deserialize)]
struct Item {
    publishedfileid: String,
    consumer_app_id: Option<u32>,
    title: Option<String>,
    preview_url: Option<String>,
    #[serde(default)]
    subscriptions: u64,
    #[serde(default)]
    tags: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    tag: String,
}

impl Query {
    fn parameters(&self) -> Vec<(&'static str, String)> {
        let text = self.text.trim();
        let sort = match self.sort {
            Sort::Best if text.is_empty() => "trend",
            Sort::Best => "textsearch",
            Sort::Popular => "totaluniquesubscribers",
            Sort::Newest => "mostrecent",
        };
        let mut parameters = vec![
            ("appid", WALLPAPER_ENGINE.to_string()),
            ("browsesort", sort.into()),
            ("p", self.page.max(1).to_string()),
        ];
        if !text.is_empty() {
            parameters.push(("searchtext", text.into()));
        }
        if sort == "trend" {
            parameters.push(("days", "7".into()));
        }
        parameters.extend(self.wanted().map(|tag| ("requiredtags[]", tag.into())));
        parameters
    }

    fn wanted(&self) -> impl Iterator<Item = &str> {
        ALWAYS
            .into_iter()
            .chain(self.tags.iter().map(String::as_str))
    }

    fn accept(&self, item: Item) -> Option<Found> {
        let tags: Vec<_> = item.tags.into_iter().map(|tag| tag.tag).collect();
        let has = |wanted: &str| tags.iter().any(|tag| tag == wanted);
        if item.consumer_app_id != Some(WALLPAPER_ENGINE) || has(PROGRAM) || !self.wanted().all(has)
        {
            return None;
        }
        Some(Found {
            id: item.publishedfileid,
            title: item.title?,
            preview: item.preview_url.filter(|address| !address.is_empty()),
            subscriptions: item.subscriptions,
            tags,
        })
    }
}

pub fn search(query: &Query) -> Result<Page<Found>, String> {
    let page = http::AGENT
        .get(SEARCH)
        .query_pairs(query.parameters())
        .call()
        .and_then(|mut response| response.body_mut().read_to_string())
        .map_err(|error| http::failed(SITE, &error))?;
    let ids = result_ids(&page);
    if ids.is_empty() {
        // Tells an empty result from a page that has changed.
        return if page.contains("window.SSR") {
            Ok(Page {
                items: vec![],
                more: false,
            })
        } else {
            Err(format!("{SITE} sent a page this app does not understand"))
        };
    }
    Ok(Page {
        items: details(&ids)?
            .into_iter()
            .filter_map(|item| query.accept(item))
            .collect(),
        more: true,
    })
}

/// Only results with an animated preview, which are small GIF files.
pub fn search_gifs(query: &Query) -> Result<Page<Found>, String> {
    let mut page = search(query)?;
    // Only the type of the file tells whether a preview is a GIF.
    let are_gifs: Vec<bool> = thread::scope(|scope| {
        let checks: Vec<_> = page
            .items
            .iter()
            .map(|found| scope.spawn(|| found.preview.as_deref().is_some_and(is_gif)))
            .collect();
        checks
            .into_iter()
            .map(|check| check.join().unwrap_or(false))
            .collect()
    });
    let mut are_gifs = are_gifs.into_iter();
    page.items.retain(|_| are_gifs.next() == Some(true));
    Ok(page)
}

fn is_gif(address: &str) -> bool {
    address.starts_with(PREVIEWS)
        && http::AGENT.head(address).call().is_ok_and(|response| {
            response
                .headers()
                .get("content-type")
                .is_some_and(|kind| kind == "image/gif")
        })
}

/// The preview of a wallpaper.
pub fn download_preview(id: &str) -> Result<Vec<u8>, String> {
    let id: u64 = id.parse().map_err(|_| "This GIF does not exist")?;
    let any = Query {
        text: String::new(),
        tags: vec![],
        sort: Sort::Best,
        page: 1,
    };
    let address = details(&[id.to_string()])?
        .into_iter()
        .find_map(|item| any.accept(item)?.preview)
        .filter(|address| address.starts_with(PREVIEWS))
        .ok_or("This GIF is not available any more")?;
    http::bytes(SITE, &address, MAX_ANIMATION_BYTES)
}

fn details(ids: &[String]) -> Result<Vec<Item>, String> {
    let mut form = vec![("itemcount".to_owned(), ids.len().to_string())];
    form.extend(
        ids.iter()
            .enumerate()
            .map(|(index, id)| (format!("publishedfileids[{index}]"), id.clone())),
    );
    let answer: Answer = http::json(SITE, http::AGENT.post(DETAILS).send_form(form))?;
    Ok(answer.response.publishedfiledetails)
}

/// The numbers in the data of the page, which looks like
/// `\"publishedfileid\":\"123\"` with a varying number of backslashes.
fn result_ids(page: &str) -> Vec<String> {
    let mut ids: Vec<String> = vec![];
    for part in page.split("publishedfileid").skip(1) {
        let id: String = part
            .trim_start_matches(['\\', '"', ':', ' '])
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !id.is_empty() && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// Shows the page of a wallpaper in Steam, where the user can subscribe to it.
pub fn open_in_steam(id: &str) -> Result<(), String> {
    let id: u64 = id.parse().map_err(|_| "This wallpaper does not exist")?;
    let address = HSTRING::from(format!("steam://url/CommunityFilePage/{id}"));
    // SAFETY: All strings outlive the call and end with a zero.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &address,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Documented: values up to 32 are errors.
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err("Steam could not be opened".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(tags: &[&str]) -> Query {
        Query {
            text: "bleach".into(),
            tags: tags.iter().map(ToString::to_string).collect(),
            sort: Sort::Best,
            page: 1,
        }
    }

    #[test]
    fn finds_the_results_in_a_page() {
        let page = r#"{\"publishedfileid\":\"12\"},{\\\"publishedfileid\\\":\\\"34\\\"}
            "publishedfileid":"12" publishedfileids "#;
        assert_eq!(result_ids(page), ["12", "34"]);
    }

    #[test]
    fn accepts_only_what_was_asked_for() {
        let item = |tags: &[&str]| Item {
            publishedfileid: "1".into(),
            consumer_app_id: Some(WALLPAPER_ENGINE),
            title: Some("A".into()),
            preview_url: Some(String::new()),
            subscriptions: 0,
            tags: tags.iter().map(|tag| Tag { tag: (*tag).into() }).collect(),
        };
        let video = query(&["Video"]);
        let found = video.accept(item(&["Wallpaper", "Everyone", "Video"]));
        assert_eq!(found.unwrap().preview, None);
        assert!(video.accept(item(&["Wallpaper", "Everyone"])).is_none());
        assert!(
            video
                .accept(item(&["Wallpaper", "Mature", "Video"]))
                .is_none()
        );
        let program = item(&["Wallpaper", "Everyone", "Application"]);
        assert!(query(&[]).accept(program).is_none());
    }

    #[test]
    #[ignore = "needs the internet"]
    fn real_search() {
        let page = search(&query(&["Video", "Anime"])).unwrap();
        for found in &page.items {
            println!("{found:?}");
        }
        assert!(page.items.len() > 10);
    }

    #[test]
    #[ignore = "needs the internet"]
    fn real_gifs() {
        let page = search_gifs(&query(&[])).unwrap();
        assert!(!page.items.is_empty());
        for found in &page.items {
            println!("{found:?}");
        }
        let data = download_preview(&page.items[0].id).unwrap();
        let picture = crate::picture::Picture::from_data(data).unwrap();
        println!("{} frames", picture.frames().unwrap().count());
        picture.check().unwrap();
    }
}
