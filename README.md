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
full-width photo, and the About, Contact, and Privacy pages use a paper panel.
Edit `static/style.css` to change these treatments.

## Comments and moderation

Story pages let visitors submit comments. New comments are private until
manually approved in Firebase; only approved comments and their counts appear
publicly. To approve a comment, review it in the Firebase console and set its
`approved` field to `true`. Set it back to `false` to hide it. Existing comments
without an `approved` field remain hidden until reviewed and approved.

The Firebase web config is in `static/comments.js`. It is public by design; access
is controlled by Firestore security rules. The rules allow new comments only as
pending and prevent public edits or deletes. Firebase project administrators
can moderate comments in the console. App Check and write-rate limiting still
need separate Firebase configuration.

### Firebase setup

This project's default Firestore database is already provisioned in
`africa-south1` (Johannesburg), and the rules below live in `firestore.rules`.
After editing them, deploy with:

    firebase deploy --only firestore:rules

To recreate the setup from scratch:

1. Open the [Firebase console](https://console.firebase.google.com/) for the
   `between-homes-1c760` project and create a Firestore database.
2. In **Firestore Database → Rules**, publish rules that allow reads of approved
   comments, accept validated pending comments, and block public edits and
   deletes:

       rules_version = '2';
       service cloud.firestore {
         match /databases/{database}/documents {
           match /comments/{commentId} {
             allow read: if resource.data.approved == true;
             allow create: if request.resource.data.keys().hasOnly(
                 ['slug', 'name', 'body', 'approved', 'createdAt'])
               && request.resource.data.slug is string
               && request.resource.data.slug.size() > 0
               && request.resource.data.slug.size() <= 200
               && request.resource.data.name is string
               && request.resource.data.name.size() > 0
               && request.resource.data.name.size() <= 60
               && request.resource.data.body is string
               && request.resource.data.body.size() > 0
               && request.resource.data.body.size() <= 1000
               && request.resource.data.approved == false
               && request.resource.data.createdAt == request.time;
             allow update, delete: if false;
           }
         }
       }

3. Optionally add the site's domain under **Authentication → Settings →
   Authorized domains** if you later enable Firebase Auth.

There is no login or rate limiting yet: anyone can submit a pending comment, so
review it before approval. Names and comment bodies are inserted with
`textContent`, never as HTML, so comments are escaped when displayed.

The site publishes `/robots.txt` and a dynamic `/sitemap.xml`. The sitemap uses
`SITE_ORIGIN` in `src/main.rs`, which defaults to the Firebase Hosting domain;
change it to your verified custom domain before submitting that domain to
Search Console. Add `ads.txt` only after AdSense approval and using the account's
exact instructions. For visitors in regions where Google requires consent,
configure a Google-certified consent management platform in the AdSense
account; a site privacy policy is not a substitute for that setup.

Rename the site by editing `SITE`, `SITE_ORIGIN`, and `TAGLINE` at the top of
`src/main.rs`.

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
