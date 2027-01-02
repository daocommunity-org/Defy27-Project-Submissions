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
  assert.ok(
    Array.from(text.replace(project.sourceCodeUrl, "").split("\n\n")[1])
      .length *
      2 +
      40 +
      23 <=
      280,
  );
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
