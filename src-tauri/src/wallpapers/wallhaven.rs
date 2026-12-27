//! Pictures from wallhaven.cc, with its documented API:
//! https://wallhaven.cc/help/api

use serde::{Deserialize, Serialize};

use super::{Page, Sort, http};

const SITE: &str = "Wallhaven";
const API: &str = "https://wallhaven.cc/api/v1";
const PICTURES: &str = "https://w.wallhaven.cc/";
const MAX_BYTES: u64 = 100 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    General,
    Anime,
    People,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    text: String,
    category: Option<Category>,
    /// A tag that all results have.
    topic: Option<String>,
    /// Smallest size, such as `1920x1080`.
    at_least: Option<String>,
    /// Such as `16x9`.
    ratio: Option<String>,
    sort: Sort,
    page: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    id: String,
    preview: String,
    resolution: String,
}

#[derive(Deserialize)]
struct Answer<T> {
    data: T,
    meta: Option<Meta>,
}

#[derive(Deserialize)]
struct Meta {
    current_page: u32,
    last_page: u32,
}

#[derive(Deserialize)]
struct Item {
    id: String,
    resolution: String,
    path: String,
    thumbs: Thumbs,
}

#[derive(Deserialize)]
struct Thumbs {
    small: String,
}

impl Query {
    fn parameters(&self) -> Vec<(&'static str, String)> {
        let text = self.text.trim();
        let categories = match self.category {
            None => "111",
            Some(Category::General) => "100",
            Some(Category::Anime) => "010",
            Some(Category::People) => "001",
        };
        let sorting = match self.sort {
            // Only has pictures of the last month, too few for a topic.
            Sort::Best if text.is_empty() && self.topic.is_none() => "toplist",
            Sort::Best => "relevance",
            Sort::Popular => "favorites",
            Sort::Newest => "date_added",
        };
        let mut parameters = vec![
            ("categories", categories.into()),
            // Only pictures that are safe for work.
            ("purity", "100".into()),
            ("sorting", sorting.into()),
            ("page", self.page.max(1).to_string()),
        ];
        let topic = self.topic.iter().map(|topic| format!("+\"{topic}\""));
        let words: Vec<_> = topic.chain([text.to_owned()]).collect();
        let words = words.join(" ");
        if !words.trim().is_empty() {
            parameters.push(("q", words.trim().into()));
        }
        parameters.extend(self.at_least.clone().map(|size| ("atleast", size)));
        parameters.extend(self.ratio.clone().map(|ratio| ("ratios", ratio)));
        parameters
    }
}

pub fn search(query: &Query) -> Result<Page<Found>, String> {
    let answer: Answer<Vec<Item>> = http::json(
        SITE,
        http::AGENT
            .get(format!("{API}/search"))
            .query_pairs(query.parameters())
            .call(),
    )?;
    Ok(Page {
        items: answer
            .data
            .into_iter()
            .map(|item| Found {
                id: item.id,
                preview: item.thumbs.small,
                resolution: item.resolution,
            })
            .collect(),
        more: answer
            .meta
            .is_some_and(|meta| meta.current_page < meta.last_page),
    })
}

/// The picture in full size.
pub fn download(id: &str) -> Result<Vec<u8>, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("This picture does not exist".into());
    }
    let answer: Answer<Item> = http::json(SITE, http::AGENT.get(format!("{API}/w/{id}")).call())?;
    let address = answer.data.path;
    if !address.starts_with(PICTURES) {
        return Err(format!("{SITE} sent an unexpected address"));
    }
    http::AGENT
        .get(address)
        .call()
        .and_then(|mut response| {
            response
                .body_mut()
                .with_config()
                .limit(MAX_BYTES)
                .read_to_vec()
        })
        .map_err(|error| http::failed(SITE, &error))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str) -> Query {
        Query {
            text: text.into(),
            category: Some(Category::Anime),
            topic: Some("digital art".into()),
            at_least: Some("2560x1440".into()),
            ratio: Some("16x9".into()),
            sort: Sort::Best,
            page: 1,
        }
    }

    #[test]
    fn searches_only_for_safe_pictures() {
        let sorting = |text: &str, topic: Option<&str>| {
            let topic = topic.map(Into::into);
            let parameters = Query {
                topic,
                ..query(text)
            }
            .parameters();
            assert!(parameters.contains(&("purity", "100".into())));
            parameters
                .into_iter()
                .find(|(name, _)| *name == "sorting")
                .unwrap()
                .1
        };
        assert_eq!(sorting(" ", None), "toplist");
        assert_eq!(sorting(" ", Some("sea")), "relevance");
        assert_eq!(sorting("sea", None), "relevance");
        let words = ("q", "+\"digital art\" sea".into());
        assert!(query("sea").parameters().contains(&words));
    }

    #[test]
    fn refuses_ids_that_are_no_ids() {
        assert!(download("../search").is_err());
        assert!(download("").is_err());
    }

    #[test]
    #[ignore = "needs the internet"]
    fn real_search_and_download() {
        let page = search(&query("bleach")).unwrap();
        println!(
            "{} more {} {:?}",
            page.items.len(),
            page.more,
            page.items[0]
        );
        let data = download(&page.items[0].id).unwrap();
        let (image, format) = crate::picture::read(&data).unwrap();
        println!("{} bytes {:?} {format:?}", data.len(), image.dimensions());
        assert!(image.width() >= 2560);
    }
}
