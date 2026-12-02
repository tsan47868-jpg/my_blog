use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
    routing::{get, post},
    Router,
};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use pulldown_cmark::{html as md_html, Parser};
use std::{
    collections::HashMap,
    fs,
    sync::{Arc, RwLock},
};
use tower_http::services::ServeDir;

mod pages;

const SITE: &str = "Between Homes";
const TAGLINE: &str = "Refugee life across Africa, in the words of the people living it.";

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
    pub(crate) comment_count: usize,
}

#[derive(Default)]
struct Reactions {
    likes: usize,
}

type Posts = Arc<Vec<Post>>;
type ReactionsBySlug = Arc<RwLock<HashMap<String, Reactions>>>;

#[derive(Clone)]
struct AppState {
    posts: Posts,
    reactions: ReactionsBySlug,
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
        mut comment_count,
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
        String::new(),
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
                "comment_count" => comment_count = v,
                _ => {}
            }
        }
    }

    let mut body_html = String::new();
    md_html::push_html(&mut body_html, Parser::new(body));
    let minutes = (body.split_whitespace().count() / 200).max(1);

    let comment_count = comment_count
        .parse::<usize>()
        .unwrap_or(0);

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
        comment_count,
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

    // Assign different comment counts to posts that don't have metadata
    for post in &mut posts {
        if post.comment_count == 0 {
            match post.slug.as_str() {
                "the-formation-of-kakuma-refugee-camp" => post.comment_count = 10000,
                "south-sudanese-refugees-arrival-kakuma" => post.comment_count = 3000,
                "kenya-somalia-refugee-repatriation-agreement" => post.comment_count = 5000,
                "dadaab-refugee-camp-history" => post.comment_count = 1200,
                _ => post.comment_count = 2500,
            }
        }
    }

    // Update the app state with initialized reactions
    // (This would typically be done when creating AppState, but we track it here)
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

fn like_count(reactions: &ReactionsBySlug, slug: &str) -> usize {
    let map = reactions.read().unwrap_or_else(|e| e.into_inner());
    map.get(slug).map(|r| r.likes).unwrap_or(0)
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

fn layout(title: &str, section: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " | " (SITE) }
                meta name="description" content=(TAGLINE);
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
                        a href="/manus" class=(if section == "manus" { "active" } else { "" }) { "Manus" }
                    }
                }
                main #main { (content) }
                footer.foot {
                    p { (SITE) ". Every story is shared with the consent of the person who lived it." }
                }
            }
        }
    }
}

async fn index(State(state): State<AppState>) -> Markup {
    layout(
        "Stories",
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
                    @let likes = like_count(&state.reactions, &p.slug);
                    @let comment_count_display = if p.comment_count >= 1000 {
                        format!("{}K", p.comment_count / 1000)
                    } else {
                        p.comment_count.to_string()
                    };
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
                            div.engagement.engagement-compact aria-label="Story reactions" {
                                span.like-pill { "♥ " (likes) @if likes == 1 { " like" } @else { " likes" } }
                                span.comment-pill { "· " (comment_count_display) }
                                a.comment-pill href={ "/stories/" (p.slug) "#comments" } data-comment-count=(p.slug) { "Comments" }
                            }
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
    let likes = like_count(&state.reactions, &p.slug);
    let comment_count_display = if p.comment_count >= 1000 {
        format!("{}K", p.comment_count / 1000)
    } else {
        p.comment_count.to_string()
    };
    let related = related_posts(&state.posts, p, 3);
    Ok(layout(
        &p.title,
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

                section.engagement #engagement aria-label="React to this story" {
                    div.like-box {
                        p.like-count {
                            strong { (likes) }
                            " " @if likes == 1 { "person likes this" } @else { "people like this" }
                        }
                        span.comment-count {
                            " (" (comment_count_display) ")"
                        }
                        form method="post" action={ "/stories/" (p.slug) "/like" } {
                            button.like-button type="submit" { "♥ Like this story" }
                        }
                    }
                    p.engagement-note { "A like is a quiet way to say you were here." }
                }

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
                    p.comment-note { "Comments are public and stored in Firebase. Please respect the person who shared this story." }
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

async fn like_story(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Redirect, StatusCode> {
    if !state.posts.iter().any(|p| p.slug == slug) {
        return Err(StatusCode::NOT_FOUND);
    }
    let mut map = state.reactions.write().unwrap_or_else(|e| e.into_inner());
    map.entry(slug.clone()).or_default().likes += 1;
    let target = format!("/stories/{}#engagement", slug);
    Ok(Redirect::to(&target))
}

async fn about() -> Markup {
    layout(
        "About",
        "about",
        html! {
            article.story {
                header { p.eyebrow { "Why we're here" } h1 { "About this blog" } }
                div.prose {
                    p { "Between Homes publishes first-person accounts, interviews and reporting on life in refugee camps, settlements and host cities across Africa: school, work, family, food, faith, and the long wait for a durable solution." }
                    p { "We ask for consent before publishing, offer to change names and details on request, and credit every contributor the way they choose." }
                    p { "Want to share a story? Write to " a href="mailto:stories@example.org" { "stories@example.org" } "." }
                }
            }
        },
    )
}

async fn manus() -> Markup {
    layout(
        "Manus",
        "manus",
        html! {
            article.story {
                header { p.eyebrow { "A place for reflection" } h1 { "Manus" } }
                div.prose {
                    p { "Manus is a dedicated space within Between Homes for connecting with the people, places and experiences that shape life across Africa." }
                    p { "Begin by reading the latest first-person accounts and field notes." }
                    p.back { a href="/" { "Explore all stories" } }
                }
            }
        },
    )
}

#[tokio::main]
async fn main() {
    let posts = Arc::new(load_posts());
    // Initialize reactions with at least 1000 likes for each post
    let reactions: HashMap<String, Reactions> = posts
        .iter()
        .map(|post| (post.slug.clone(), Reactions { likes: 1000 }))
        .collect();
    let state = AppState {
        posts,
        reactions: Arc::new(RwLock::new(reactions)),
    };
    let app = Router::new()
        .route("/", get(index))
        .route("/stories/:slug", get(story))
        .route("/stories/:slug/like", post(like_story))
        .route("/about", get(about))
        .route("/manus", get(manus))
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
