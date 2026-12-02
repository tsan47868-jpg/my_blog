// Comments are stored in Cloud Firestore and loaded directly by the browser.
// The Firebase web config is public by design; access is controlled by
// Firestore security rules (see README.md).
import { initializeApp } from "https://www.gstatic.com/firebasejs/10.12.2/firebase-app.js";
import {
  getFirestore,
  collection,
  addDoc,
  query,
  where,
  onSnapshot,
  getCountFromServer,
  serverTimestamp,
} from "https://www.gstatic.com/firebasejs/10.12.2/firebase-firestore.js";

const firebaseConfig = {
  apiKey: "AIzaSyAqZNZhLGnn05zUE965JVjgKTgs0LMS8Bw",
  authDomain: "between-homes-1c760.firebaseapp.com",
  projectId: "between-homes-1c760",
  storageBucket: "between-homes-1c760.firebasestorage.app",
  messagingSenderId: "618997334813",
  appId: "1:618997334813:web:7197963a184efd607ad7f4",
  measurementId: "G-V1NWDFH7VS",
};

const app = initializeApp(firebaseConfig);
const db = getFirestore(app);
const commentsRef = collection(db, "comments");

const dateFormat = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
});

function commentDate(value) {
  if (value && typeof value.toDate === "function") return value.toDate();
  return null;
}

// Comments are plain text: strip any HTML tags and normalise whitespace before
// saving and before displaying, so markup can never render as code or HTML.
function plainText(value, maxLength) {
  let text = String(value ?? "")
    .replace(/<(script|style)\b[^>]*>[\s\S]*?<\/\1>/gi, " ")
    .replace(/<!--[\s\S]*?-->/g, " ");
  if (typeof DOMParser === "function") {
    text = new DOMParser().parseFromString(text, "text/html").body.textContent ?? "";
  } else {
    text = text.replace(/<[^>]*>/g, "");
  }
  return text
    .replace(/\r\n/g, "\n")
    .replace(/[ \t]+/g, " ")
    .replace(/\n{3,}/g, "\n\n")
    .trim()
    .slice(0, maxLength);
}

function buildComment(doc) {
  const data = doc.data();
  const item = document.createElement("li");
  item.className = "comment";

  const name = document.createElement("p");
  name.className = "comment-name";
  name.textContent = plainText(data.name, 60) || "Anonymous";

  const when = document.createElement("time");
  when.className = "comment-time";
  const created = commentDate(data.createdAt);
  when.textContent = created ? dateFormat.format(created) : "Just now";
  if (created) when.dateTime = created.toISOString();

  const body = document.createElement("p");
  body.className = "comment-body";
  body.textContent = plainText(data.body, 1000);

  item.append(name, when, body);
  return item;
}

function oldestFirst(a, b) {
  const timeA = commentDate(a.data().createdAt)?.getTime() ?? 0;
  const timeB = commentDate(b.data().createdAt)?.getTime() ?? 0;
  return timeA - timeB;
}

const section = document.querySelector("#comments[data-slug]");

if (section) {
  const slug = section.dataset.slug;
  const list = section.querySelector("#comment-list");
  const empty = section.querySelector("#comment-empty");
  const count = section.querySelector("#comment-count");
  const form = section.querySelector("#comment-form");
  const nameInput = section.querySelector("#comment-name");
  const bodyInput = section.querySelector("#comment-body");
  const status = section.querySelector("#comment-status");
  const button = form.querySelector("button");

  const commentsQuery = query(
    commentsRef,
    where("slug", "==", slug),
    where("approved", "==", true),
  );

  onSnapshot(
    commentsQuery,
    (snapshot) => {
      const docs = snapshot.docs.slice().sort(oldestFirst);
      list.replaceChildren(...docs.map(buildComment));
      list.hidden = docs.length === 0;
      empty.hidden = docs.length > 0;
      empty.textContent =
        docs.length === 0
          ? "No approved comments yet. New comments are reviewed before appearing."
          : "";
      count.textContent = docs.length > 0 ? ` (${docs.length})` : "";
    },
    (error) => {
      console.error("Could not load comments:", error);
      empty.hidden = false;
      empty.textContent =
        "Comments are unavailable right now. If this is a new setup, check the Firestore security rules.";
    },
  );

  form.addEventListener("submit", async (event) => {
    event.preventDefault();

    const name = plainText(nameInput.value, 60);
    const body = plainText(bodyInput.value, 1000);

    if (!name || !body) {
      status.textContent = "Please add your name and a comment.";
      return;
    }

    button.disabled = true;
    status.textContent = "Posting…";

    try {
      await addDoc(commentsRef, {
        slug,
        name,
        body,
        approved: false,
        createdAt: serverTimestamp(),
      });
      form.reset();
      status.textContent = "Thank you — your comment is awaiting review.";
      nameInput.focus();
    } catch (error) {
      console.error("Could not post comment:", error);
      status.textContent =
        "Sorry, your comment could not be posted. Please try again.";
    } finally {
      button.disabled = false;
    }
  });
}

// Story cards show the number of comments that have passed moderation.
document.querySelectorAll("[data-comment-count]").forEach(async (link) => {
  const slug = link.dataset.commentCount;
  if (!slug) return;

  try {
    const snapshot = await getCountFromServer(
      query(
        commentsRef,
        where("slug", "==", slug),
        where("approved", "==", true),
      ),
    );
    const total = snapshot.data().count;
    link.textContent = total === 1 ? "1 comment" : `${total} comments`;
  } catch (error) {
    console.error(`Could not count comments for ${slug}:`, error);
  }
});
