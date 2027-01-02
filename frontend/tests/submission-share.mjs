import assert from "node:assert/strict";
import test from "node:test";
import { submissionShare } from "../src/lib/projects/submission-share.ts";

const project = {
  name: "Build & ship #1",
  tagline: "A faster way to build",
  liveDemoUrl: "https://demo.example/?a=1&b=2",
  sourceCodeUrl: "https://github.com/example/project",
  sponsorApplications: [{ feedbackComment: "private feedback" }],
};

test("composers include public details and organizer attribution", () => {
  const { x, linkedin, post } = submissionShare(project, "Builders", "Tools");
  for (const url of [x, linkedin]) {
    const text = new URL(url).searchParams.get("text");
    assert.ok(text.includes(project.name));
    assert.ok(text.includes(project.tagline));
    assert.ok(text.includes(project.liveDemoUrl));
    assert.ok(!text.includes("private feedback"));
  }
  assert.ok(new URL(x).searchParams.get("text").includes("@defy_2027"));
  assert.equal(new URL(linkedin).searchParams.get("text"), post);
  for (const field of [
    "Builders",
    "Tools",
    "DAO Community",
    "https://www.linkedin.com/company/daovitcc/posts/",
    project.sourceCodeUrl,
  ])
    assert.ok(post.includes(field));
});

test("long Unicode content keeps attribution and falls back to the source", () => {
  const { x } = submissionShare(
    {
      ...project,
      liveDemoUrl: null,
      name: "界".repeat(80),
      tagline: "🚀".repeat(200),
    },
    "Builders",
  );
  const text = new URL(x).searchParams.get("text");
  assert.ok(text.includes("@defy_2027"));
  assert.ok(text.includes(project.sourceCodeUrl));
  const body = text.replace(project.sourceCodeUrl, "");
  const unicode = Array.from(body).filter((char) => char.charCodeAt(0) > 127);
  assert.ok(Array.from(body).length + unicode.length + 23 <= 280);
  assert.ok(text.includes("界".repeat(80)));
  assert.ok(text.includes("🚀"));
  assert.ok(!text.includes("�"));
});

test("LinkedIn keeps complete links and the organizer when both URLs are long", () => {
  const liveDemoUrl = "https://demo.example/".padEnd(2048, "a");
  const sourceCodeUrl = "https://github.com/example/".padEnd(2048, "b");
  const { post, linkedin } = submissionShare(
    { ...project, liveDemoUrl, sourceCodeUrl },
    "Builders",
    "Tools",
  );
  assert.ok(post.length <= 3000);
  assert.ok(post.includes(liveDemoUrl));
  assert.ok(!post.includes("Source code"));
  assert.ok(post.endsWith("https://www.linkedin.com/company/daovitcc/posts/"));
  assert.equal(new URL(linkedin).searchParams.get("text"), post);
});

test("the short description appears in the dialog and both drafts", () => {
  const description = "Compare swap fees across chains before you sign.";
  const share = submissionShare(
    project,
    "Builders",
    "Tools",
    description + " More details follow.",
  );
  assert.equal(share.description, description);
  for (const url of [share.x, share.linkedin]) {
    const text = new URL(url).searchParams.get("text");
    assert.ok(text.includes(description));
    assert.ok(!text.includes("More details"));
  }
});

test("the tagline stands in for an empty description without repetition", () => {
  const share = submissionShare(project, "Builders", "Tools", "");
  assert.equal(share.description, project.tagline);
  assert.equal(share.post.split(project.tagline).length, 2);
});

test("sharing still works without browser sentence segmentation", () => {
  const original = Intl.Segmenter;
  try {
    Intl.Segmenter = undefined;
    const { description, x } = submissionShare(
      { ...project, tagline: "🚀".repeat(140) },
      "Builders",
      "Tools",
      "A short introduction.",
    );
    assert.equal(description, "🚀".repeat(140));
    const text = new URL(x).searchParams.get("text");
    assert.ok(text.includes("🚀"));
    assert.ok(text.includes("@defy_2027"));
    assert.ok(!text.includes("�"));
  } finally {
    Intl.Segmenter = original;
  }
});
