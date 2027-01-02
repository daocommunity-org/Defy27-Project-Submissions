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

test("only X is offered with public details and organizer attribution", () => {
  const share = submissionShare(project);
  assert.deepEqual(Object.keys(share).sort(), ["description", "x"]);
  const text = new URL(share.x).searchParams.get("text");
  assert.ok(text.includes(project.name));
  assert.ok(text.includes(project.tagline));
  assert.ok(text.includes(project.liveDemoUrl));
  assert.ok(text.includes("@defy_2027"));
  assert.ok(!text.includes("private feedback"));
});

test("long Unicode content keeps attribution and falls back to the source", () => {
  const { x } = submissionShare({
    ...project,
    liveDemoUrl: null,
    name: "界".repeat(80),
    tagline: "🚀".repeat(200),
  });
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

test("the short description appears in the dialog and the X draft", () => {
  const description = "Compare swap fees across chains before you sign.";
  const share = submissionShare(project, description + " More details follow.");
  assert.equal(share.description, description);
  const text = new URL(share.x).searchParams.get("text");
  assert.ok(text.includes(description));
  assert.ok(!text.includes("More details"));
});

test("the tagline stands in for an empty description without repetition", () => {
  const share = submissionShare(project, "");
  assert.equal(share.description, project.tagline);
  assert.equal(
    new URL(share.x).searchParams.get("text").split(project.tagline).length,
    2,
  );
});

test("sharing still works without browser sentence segmentation", () => {
  const original = Intl.Segmenter;
  try {
    Intl.Segmenter = undefined;
    const { description, x } = submissionShare(
      { ...project, tagline: "🚀".repeat(140) },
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
