# Between Homes

A blog about refugee life in Africa, built with Rust (Axum + Maud).

Run: `cargo run`, then open http://localhost:3000

Publish: add a Markdown file to `posts/` with this header, then restart the server:

    ---
    title: Your title
    date: 2026-03-01
    place: Camp or city, Country
    author: Writer's name
    summary: One sentence for the home page.
    image: /static/images/your-photo.jpg
    image_alt: Describe the photo for screen readers.
    image_caption: Optional caption shown under the photo on the story page.
    ---

The `image` field is optional. Put image files in `static/images/` and reference
them as `/static/images/<filename>`, or use a full `https://...` URL. A post with
an image gets a thumbnail in the home ledger and a full photo at the top of the
story. The first (newest) story is shown as a larger featured card.

Sections are styled differently on purpose: the home page is a dark "dispatch
desk" with image-led cards, story pages are a narrow reading column with a
full-width photo, and the About page is a separate paper panel. Edit
`static/style.css` to change these treatments.

## Likes and comments

Every story page has a like button and a comment form. Counts also appear on the
home page cards. These interactions are stored in memory for now, so they reset
when the server restarts. To keep them permanently, replace the `RwLock<HashMap>`
in `src/main.rs` with a database or file-backed store. There is no login yet:
comments are open, trimmed, length-limited, and escaped when displayed.

Rename the site by editing `SITE` and `TAGLINE` at the top of `src/main.rs`.
