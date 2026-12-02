use axum::{
    extract::{Path, State},
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use pulldown_cmark::{html as md_html, Parser};
use std::{fs, sync::Arc};
use tower_http::services::ServeDir;

mod pages;

const SITE: &str = "Between Homes";
const SITE_ORIGIN: &str = "https://between-homes-1c760.web.app";
const TAGLINE: &str = "Stories and context on refugee life across Africa.";

pub(crate) struct Post {
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) date: String,
    pub(crate) place: String,
    pub(crate) author: String,
    pub(crate) summary: String,
    pub(crate) image: String,
    pub(crate) image_alt: String,
    pub(crate) image_caption: String,
    pub(crate) featured: bool,
    pub(crate) body_html: String,
    pub(crate) minutes: usize,
}

type Posts = Arc<Vec<Post>>;

#[derive(Clone)]
struct AppState {
    posts: Posts,
}

// Posts are Markdown files in /posts with a small header:
// ---
// title: ...
// date: 2026-01-31
// place: Kakuma, Kenya
// author: Writer's name
// summary: One sentence shown on the home page.
// image: /static/images/example.jpg
// image_alt: Description of the image for screen readers.
// image_caption: Optional caption shown under the image.
// featured: true (optional; pins the post to the top of the home page)
// ---
fn parse_post(slug: &str, raw: &str) -> Post {
    let raw = raw.replace("\r\n", "\n");
    let (meta, body) = raw
        .strip_prefix("---\n")
        .and_then(|r| r.split_once("\n---\n"))
        .unwrap_or(("", raw.as_str()));

    let (
        mut title,
        mut date,
        mut place,
        mut author,
        mut summary,
        mut image,
        mut image_alt,
        mut image_caption,
        mut featured,
    ) = (
        slug.to_string(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        false,
    );
    for line in meta.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .unwrap_or(v)
                .to_string();
            match k.trim() {
                "title" => title = v,
                "date" => date = v,
                "place" => place = v,
                "author" => author = v,
                "summary" => summary = v,
                "image" => image = v,
                "image_alt" => image_alt = v,
                "image_caption" => image_caption = v,
                "featured" => featured = v.eq_ignore_ascii_case("true") || v == "1",
                _ => {}
            }
        }
    }

    let mut body_html = String::new();
    md_html::push_html(&mut body_html, Parser::new(body));
    let minutes = (body.split_whitespace().count() / 200).max(1);

    Post {
        slug: slug.to_string(),
        title,
        date,
        place,
        author,
        summary,
        image,
        image_alt,
        image_caption,
        featured,
        body_html,
        minutes,
    }
}

fn load_posts() -> Vec<Post> {
    let mut posts: Vec<Post> = fs::read_dir("posts")
        .expect("create a ./posts folder")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |x| x == "md"))
        .filter_map(|e| {
            let slug = e.path().file_stem()?.to_string_lossy().to_string();
            let raw = fs::read_to_string(e.path()).ok()?;
            Some(parse_post(&slug, &raw))
        })
        .collect();

    // Rust-rendered pages live alongside the Markdown-backed posts.
    posts.push(pages::uganda_refugee_settlements::post());

    // Featured posts first, then newest first.
    posts.sort_by(|a, b| {
        b.featured
            .cmp(&a.featured)
            .then_with(|| b.date.cmp(&a.date))
    });
    posts
}

/// Other stories, preferring ones set in the same country, then newest first.
fn related_posts<'a>(posts: &'a [Post], current: &Post, limit: usize) -> Vec<&'a Post> {
    let country = current
        .place
        .rsplit(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    let mut others: Vec<&Post> = posts
        .iter()
        .filter(|post| post.slug != current.slug)
        .collect();

    others.sort_by(|a, b| {
        let a_same_country = !country.is_empty() && a.place.to_lowercase().contains(&country);
        let b_same_country = !country.is_empty() && b.place.to_lowercase().contains(&country);
        b_same_country
            .cmp(&a_same_country)
            .then_with(|| b.date.cmp(&a.date))
    });

    others.truncate(limit);
    others
}

fn layout(title: &str, description: &str, section: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " | " (SITE) }
                meta name="description" content=(description);
                meta name="google-site-verification" content="TPBoyzy7knHM1d6UtJnIg8mESL3qj35nRxXyeCP-oA8";
                meta name="google-adsense-account" content="ca-pub-2276633078844626";
                script async crossorigin="anonymous" src="https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=ca-pub-2276633078844626" {}
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Fraunces:opsz,wght@9..144,500;9..144,700&family=Public+Sans:wght@400;600&display=swap";
                link rel="stylesheet" href="/static/style.css";
                link rel="icon" type="image/svg+xml" href="/static/favicon.svg";
                link rel="icon" href="/static/favicon.ico" sizes="32x32";
                link rel="apple-touch-icon" href="/static/icon-180.png";
                link rel="manifest" href="/static/site.webmanifest";
                meta name="theme-color" content="#1E6B66";
                @if section == "home" || section == "story" {
                    script type="module" src="/static/comments.js" {}
                }
            }
            body class=(format!("page-{}", section)) {
                a.skip href="#main" { "Skip to content" }
                header.top {
                    a.brand href="/" { (SITE) }
                    nav {
                        a href="/" class=(if section == "home" { "active" } else { "" }) { "Stories" }
                        a href="/about" class=(if section == "about" { "active" } else { "" }) { "About" }
                    }
                }
                main #main { (content) }
                footer.foot {
                    p { (SITE) ". Stories are published with the consent of the people who share them." }
                    p {
                        a href="/contact" { "Contact" }
                        " · "
                        a href="/privacy" { "Privacy policy" }
                    }
                }
            }
        }
    }
}

async fn index(State(state): State<AppState>) -> Markup {
    layout(
        "Stories",
        TAGLINE,
        "home",
        html! {
            section.hero {
                p.eyebrow { "Field notes · East Africa" }
                h1 { "Home is a place people keep making, wherever they are." }
                p.lede { (TAGLINE) }
            }
            section.ledger aria-label="Stories" {
                @if state.posts.is_empty() {
                    p.empty { "No stories yet. Add a Markdown file to the posts folder to publish the first one." }
                }
                @for (i, p) in state.posts.iter().enumerate() {
                    article class=(format!("entry{}{}", if i == 0 { " featured" } else { "" }, if p.image.is_empty() { "" } else { " with-image" })) {
                        @if !p.image.is_empty() {
                            a.entry-image href={ "/stories/" (p.slug) } aria-label=(p.title) {
                                img src=(p.image) alt=(if p.image_alt.is_empty() { p.title.as_str() } else { p.image_alt.as_str() }) loading="lazy";
                            }
                        }
                        div.entry-body {
                            p.place { (p.place) }
                            h2 { a href={ "/stories/" (p.slug) } { (p.title) } }
                            p { (p.summary) }
                            p.meta {
                                @if !p.author.is_empty() { "By " (p.author) " · " }
                                (p.date) ", " (p.minutes) " min read"
                            }
                            a.comment-pill href={ "/stories/" (p.slug) "#comments" } data-comment-count=(p.slug) { "Comments" }
                        }
                    }
                }
            }
        },
    )
}

async fn story(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Markup, StatusCode> {
    let p = state
        .posts
        .iter()
        .find(|p| p.slug == slug)
        .ok_or(StatusCode::NOT_FOUND)?;
    let related = related_posts(&state.posts, p, 3);
    let description = if p.summary.is_empty() {
        p.title.as_str()
    } else {
        p.summary.as_str()
    };
    Ok(layout(
        &p.title,
        description,
        "story",
        html! {
            article.story {
                header {
                    p.place { (p.place) }
                    h1 { (p.title) }
                    @if !p.author.is_empty() {
                        p.byline { "By " (p.author) }
                    }
                    p.meta { (p.date) ", " (p.minutes) " min read" }
                }
                @if !p.image.is_empty() {
                    figure.story-figure {
                        img src=(p.image) alt=(if p.image_alt.is_empty() { p.title.as_str() } else { p.image_alt.as_str() });
                        @if !p.image_caption.is_empty() {
                            figcaption { (p.image_caption) }
                        }
                    }
                }
                div.prose { (PreEscaped(&p.body_html)) }

                section.comments #comments data-slug=(p.slug) {
                    h2 { "Comments" span #comment-count {} }
                    p.empty #comment-empty { "Loading comments…" }
                    ul.comment-list #comment-list hidden {}
                    form.comment-form #comment-form {
                        label { "Your name" input id="comment-name" name="name" maxlength="60" autocomplete="name" required; }
                        label { "Comment" textarea id="comment-body" name="body" rows="4" maxlength="1000" required {} }
                        div.comment-actions {
                            button.comment-submit type="submit" { "Submit comment" }
                            span.comment-status #comment-status role="status" aria-live="polite" {}
                        }
                    }
                    p.comment-note { "Comments are reviewed before publication. Your name and comment will be public if approved. Please do not include private information." }
                }

                @if !related.is_empty() {
                    section.related aria-label="Related stories" {
                        h2 { "Related stories" }
                        div.related-grid {
                            @for r in &related {
                                article.related-card {
                                    @if !r.image.is_empty() {
                                        a.related-image href={ "/stories/" (r.slug) } tabindex="-1" aria-hidden="true" {
                                            img src=(r.image) alt="" loading="lazy";
                                        }
                                    }
                                    p.place { (r.place) }
                                    h3 { a href={ "/stories/" (r.slug) } { (r.title) } }
                                    p.related-summary { (r.summary) }
                                }
                            }
                        }
                    }
                }

                p.back { a href="/" { "Back to all stories" } }
            }
        },
    ))
}

async fn about() -> Markup {
    layout(
        "About",
        "Meet Gai Bur Alier and learn about Between Homes’ approach to refugee-life stories.",
        "about",
        html! {
            article.story {
                header { p.eyebrow { "Why we're here" } h1 { "About Between Homes" } }
                div.prose {
                    figure.author-profile {
                        img src="/static/images/gai-bur-alier.jpg" alt="Portrait of Gai Bur Alier" width="640" height="640";
                        figcaption { "Gai Bur Alier · Creative Developer & UI Designer" }
                    }
                    p { "Between Homes shares stories and context about life in refugee camps, settlements and host communities across Africa, including school, work, family, food, faith and the search for durable solutions." }
                    p { "We seek consent before publishing contributors' perspectives, offer to change names and details on request, and credit contributors the way they choose." }
                    p { "For questions or to share a story, contact " a href="mailto:tsan47868@gmail.com" { "tsan47868@gmail.com" } "." }
                }
            }
        },
    )
}

async fn contact() -> Markup {
    layout(
        "Contact",
        "Contact Between Homes about a story, correction, privacy request or other question.",
        "contact",
        html! {
            article.story {
                header { p.eyebrow { "Get in touch" } h1 { "Contact" } }
                div.prose {
                    p { "For story submissions, corrections, privacy requests or general questions, email Gai Bur Alier at " a href="mailto:tsan47868@gmail.com" { "tsan47868@gmail.com" } "." }
                }
            }
        },
    )
}

async fn privacy() -> Markup {
    layout(
        "Privacy Policy",
        "Learn what information Between Homes collects through moderated comments and advertising, and how to contact us about it.",
        "privacy",
        html! {
            article.story {
                header { p.eyebrow { "Your information" } h1 { "Privacy policy" } }
                div.prose {
                    p { "Between Homes is operated by Gai Bur Alier. This policy explains how the site handles information when you visit or submit a comment." }
                    h2 { "Comments" }
                    p { "If you submit a comment, we receive the name and comment text you provide, the story it relates to, and its submission time. Comments are stored using Google Firebase Firestore and are not displayed publicly until they have been reviewed and approved. Once approved, your name and comment are visible to other visitors. Do not include sensitive or private information in a comment." }
                    p { "Comments are retained until the site operator removes them. You can request removal using the contact details below." }
                    p { "To request removal of a comment or ask a privacy question, email us:" }
                    p { a href="mailto:tsan47868@gmail.com" { "tsan47868@gmail.com" } }
                    h2 { "Hosting and technical information" }
                    p { "The site is served using Google Firebase Hosting and Cloud Run. These services may process technical information such as an IP address, browser details and request logs to deliver and protect the site." }
                    h2 { "Advertising and cookies" }
                    p {
                        "This site loads Google AdSense advertising. Google and its advertising partners may use cookies or similar technologies to serve and measure ads. Depending on your settings and applicable consent, they may use information about visits to this and other sites."
                    }
                    p {
                        "Learn more in "
                        a href="https://policies.google.com/technologies/ads" rel="noopener noreferrer" { "Google's advertising and cookie information" }
                        ". You can manage ad personalization in "
                        a href="https://myadcenter.google.com/" rel="noopener noreferrer" { "My Ad Center" }
                        "."
                    }
                    p { "Third-party cookies and technologies are controlled by their providers and your browser settings. This policy may be updated when the site's services change." }
                    p.meta { "Last updated: December 2, 2026." }
                }
            }
        },
    )
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn sitemap_xml(posts: &[Post]) -> String {
    let mut paths = vec![
        "/".to_string(),
        "/about".to_string(),
        "/contact".to_string(),
        "/privacy".to_string(),
    ];
    paths.extend(posts.iter().map(|post| format!("/stories/{}", post.slug)));
    let urls = paths
        .iter()
        .map(|path| {
            format!(
                "<url><loc>{}{}</loc></url>",
                xml_escape(SITE_ORIGIN),
                xml_escape(path)
            )
        })
        .collect::<String>();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{urls}</urlset>"
    )
}

async fn robots_txt() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        format!("User-agent: *\nAllow: /\nSitemap: {SITE_ORIGIN}/sitemap.xml\n"),
    )
}

async fn sitemap(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        )],
        sitemap_xml(&state.posts),
    )
}

#[tokio::main]
async fn main() {
    let posts = Arc::new(load_posts());
    let state = AppState { posts };
    let app = Router::new()
        .route("/", get(index))
        .route("/stories/:slug", get(story))
        .route("/about", get(about))
        .route("/contact", get(contact))
        .route("/privacy", get(privacy))
        .route("/robots.txt", get(robots_txt))
        .route("/sitemap.xml", get(sitemap))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap();
    println!("Listening on http://localhost:{port}");
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitemap_includes_policy_pages_and_published_stories() {
        let post = parse_post(
            "sample-story",
            "---\ntitle: Sample\nsummary: A sample story.\n---\nStory body.",
        );
        let sitemap = sitemap_xml(&[post]);

        assert!(sitemap.contains(&format!("{SITE_ORIGIN}/privacy")));
        assert!(sitemap.contains(&format!("{SITE_ORIGIN}/contact")));
        assert!(sitemap.contains(&format!("{SITE_ORIGIN}/stories/sample-story")));
    }

    #[test]
    fn xml_escape_encodes_reserved_characters() {
        assert_eq!(xml_escape("a&b<c"), "a&amp;b&lt;c");
    }
}
