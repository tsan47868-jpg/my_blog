use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::Redirect,
    routing::{get, post},
    Router,
};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use pulldown_cmark::{html as md_html, Parser};
use serde::Deserialize;
use std::{
    collections::HashMap,
    fs,
    sync::{Arc, RwLock},
};
use tower_http::services::ServeDir;

const SITE: &str = "Between Homes";
const TAGLINE: &str = "Refugee life across Africa, in the words of the people living it.";

struct Post {
    slug: String,
    title: String,
    date: String,
    place: String,
    author: String,
    summary: String,
    image: String,
    image_alt: String,
    image_caption: String,
    body_html: String,
    minutes: usize,
}

#[derive(Clone)]
struct Comment {
    name: String,
    body: String,
}

#[derive(Default)]
struct Reactions {
    likes: usize,
    comments: Vec<Comment>,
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
    ) = (
        slug.to_string(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    );
    for line in meta.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim().to_string();
            match k.trim() {
                "title" => title = v,
                "date" => date = v,
                "place" => place = v,
                "author" => author = v,
                "summary" => summary = v,
                "image" => image = v,
                "image_alt" => image_alt = v,
                "image_caption" => image_caption = v,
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
    posts.sort_by(|a, b| b.date.cmp(&a.date)); // newest first
    posts
}

fn reaction_counts(reactions: &ReactionsBySlug, slug: &str) -> (usize, usize) {
    let map = reactions.read().unwrap_or_else(|e| e.into_inner());
    map.get(slug)
        .map(|r| (r.likes, r.comments.len()))
        .unwrap_or((0, 0))
}

fn comments_for(reactions: &ReactionsBySlug, slug: &str) -> Vec<Comment> {
    let map = reactions.read().unwrap_or_else(|e| e.into_inner());
    map.get(slug).map(|r| r.comments.clone()).unwrap_or_default()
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
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Fraunces:opsz,wght@9..144,500;9..144,700&family=Public+Sans:wght@400;600&display=swap";
                link rel="stylesheet" href="/static/style.css";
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
                    p { (SITE) ". Every story is shared with the consent of the person who lived it." }
                }
            }
        }
    }
}

async fn index(State(state): State<AppState>) -> Markup {
    layout("Stories", "home", html! {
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
                @let (likes, comments) = reaction_counts(&state.reactions, &p.slug);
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
                            a.comment-pill href={ "/stories/" (p.slug) "#comments" } {
                                (comments) @if comments == 1 { " comment" } @else { " comments" }
                            }
                        }
                    }
                }
            }
        }
    })
}

async fn story(State(state): State<AppState>, Path(slug): Path<String>) -> Result<Markup, StatusCode> {
    let p = state
        .posts
        .iter()
        .find(|p| p.slug == slug)
        .ok_or(StatusCode::NOT_FOUND)?;
    let (likes, comment_count) = reaction_counts(&state.reactions, &p.slug);
    let comments = comments_for(&state.reactions, &p.slug);
    Ok(layout(&p.title, "story", html! {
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
                    form method="post" action={ "/stories/" (p.slug) "/like" } {
                        button.like-button type="submit" { "♥ Like this story" }
                    }
                }
                p.engagement-note { "A like is a quiet way to say you were here." }
            }

            section.comments #comments {
                h2 { "Comments" @if comment_count > 0 { " (" (comment_count) ")" } }
                @if comments.is_empty() {
                    p.empty { "No comments yet. Start the conversation." }
                } @else {
                    ul.comment-list {
                        @for c in &comments {
                            li.comment {
                                p.comment-name { (c.name) }
                                p.comment-body { (c.body) }
                            }
                        }
                    }
                }
                form.comment-form method="post" action={ "/stories/" (p.slug) "/comment" } {
                    label { "Your name" input name="name" maxlength="60" required; }
                    label { "Comment" textarea name="body" rows="4" maxlength="1000" required; }
                    button type="submit" { "Post comment" }
                }
                p.comment-note { "Comments are moderated. Please respect the person who shared this story." }
            }

            p.back { a href="/" { "Back to all stories" } }
        }
    }))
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

#[derive(Deserialize)]
struct CommentInput {
    name: String,
    body: String,
}

async fn comment_story(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Form(input): Form<CommentInput>,
) -> Result<Redirect, StatusCode> {
    if !state.posts.iter().any(|p| p.slug == slug) {
        return Err(StatusCode::NOT_FOUND);
    }
    let name = input.name.trim().chars().take(60).collect::<String>();
    let body = input.body.trim().chars().take(1000).collect::<String>();
    if !name.is_empty() && !body.is_empty() {
        let mut map = state.reactions.write().unwrap_or_else(|e| e.into_inner());
        map.entry(slug.clone()).or_default().comments.push(Comment { name, body });
    }
    let target = format!("/stories/{}#comments", slug);
    Ok(Redirect::to(&target))
}

async fn about() -> Markup {
    layout("About", "about", html! {
        article.story {
            header { p.eyebrow { "Why we're here" } h1 { "About this blog" } }
            div.prose {
                p { "Between Homes publishes first-person accounts, interviews and reporting on life in refugee camps, settlements and host cities across Africa: school, work, family, food, faith, and the long wait for a durable solution." }
                p { "We ask for consent before publishing, offer to change names and details on request, and credit every contributor the way they choose." }
                p { "Want to share a story? Write to " a href="mailto:stories@example.org" { "stories@example.org" } "." }
            }
        }
    })
}

#[tokio::main]
async fn main() {
    let state = AppState {
        posts: Arc::new(load_posts()),
        reactions: Arc::new(RwLock::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/", get(index))
        .route("/stories/:slug", get(story))
        .route("/stories/:slug/like", post(like_story))
        .route("/stories/:slug/comment", post(comment_story))
        .route("/about", get(about))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
