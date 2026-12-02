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
    featured: true
    ---

Every story needs its own cover image. Put image files in `static/images/` and
reference them as `/static/images/<filename>`, or use a full `https://...` URL.
The image appears as a thumbnail in the home ledger and at the top of the story.
The first (newest) story is shown as a larger featured card. Set
`featured: true` on any post to pin it to the top of the home page; otherwise
posts are ordered newest first.

Sections are styled differently on purpose: the home page is a dark "dispatch
desk" with image-led cards, story pages are a narrow reading column with a
full-width photo, and the About page is a separate paper panel. Edit
`static/style.css` to change these treatments.

## Likes and comments

Every story page has a like button and a comment form. Likes are stored in memory,
so they reset when the server restarts. Comments are stored in Cloud Firestore
and load directly in the browser, so they persist across restarts and deploys.

The Firebase web config is in `static/comments.js`. It is public by design; access
is controlled by Firestore security rules.

### Firebase setup

This project's default Firestore database is already provisioned in
`africa-south1` (Johannesburg), and the rules below live in `firestore.rules`.
After editing them, deploy with:

    firebase deploy --only firestore:rules

To recreate the setup from scratch:

1. Open the [Firebase console](https://console.firebase.google.com/) for the
   `between-homes-1c760` project and create a Firestore database.
2. In **Firestore Database → Rules**, publish rules that allow public reads and
   validated creates, and block edits and deletes:

       rules_version = '2';
       service cloud.firestore {
         match /databases/{database}/documents {
           match /comments/{commentId} {
             allow read: if true;
             allow create: if request.resource.data.keys().hasOnly(
                 ['slug', 'name', 'body', 'createdAt'])
               && request.resource.data.slug is string
               && request.resource.data.slug.size() > 0
               && request.resource.data.slug.size() <= 200
               && request.resource.data.name is string
               && request.resource.data.name.size() > 0
               && request.resource.data.name.size() <= 60
               && request.resource.data.body is string
               && request.resource.data.body.size() > 0
               && request.resource.data.body.size() <= 1000
               && request.resource.data.createdAt == request.time;
             allow update, delete: if false;
           }
         }
       }

3. Optionally add the site's domain under **Authentication → Settings →
   Authorized domains** if you later enable Firebase Auth.

There is no login yet: anyone can post a comment, so the rules above are the
main guard against spam and abuse. Names and comment bodies are inserted with
`textContent`, never as HTML, so comments are escaped when displayed.

Rename the site by editing `SITE` and `TAGLINE` at the top of `src/main.rs`.

## Deploying

The site is a Rust server, so it runs on Cloud Run and is served through
Firebase Hosting. Both require the Firebase project to be on the Blaze plan.

1. Deploy the container from the project root:

       gcloud run deploy between-homes \
         --source . \
         --region europe-west1 \
         --allow-unauthenticated \
         --port 8080

2. Point Firebase Hosting at it:

       firebase deploy --only hosting

`firebase.json` rewrites every request to the `between-homes` Cloud Run service
in `europe-west1`. The app reads the `PORT` environment variable, falling back to
3000 for local development.
