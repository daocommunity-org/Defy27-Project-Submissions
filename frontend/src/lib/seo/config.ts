import type { Metadata } from "next";

import { stripMarkdown } from "@/lib/markdown";
import { safeExternalUrl } from "@/lib/url";

export const SITE_NAME = "Defy '27";
export const DEFAULT_TITLE = "Defy '27 | Project Submissions";
export const DEFAULT_DESCRIPTION =
  "Build, submit, and showcase hackathon projects for Defy '27.";
export const DEFAULT_OG_IMAGE = "/logo.png";

function resolveSiteUrl(): string {
  const safe = safeExternalUrl(process.env.NEXT_PUBLIC_SITE_URL);
  if (!safe) return "http://localhost:5173";
  return safe.replace(/\/+$/, "");
}

export const SITE_URL = resolveSiteUrl();

/**
 * Converts optional Markdown text into a single-line plain-text meta description
 * capped at `maxLength` characters without splitting mid-word when possible.
 */
export function truncateDescription(
  raw: string | null | undefined,
  fallback: string = DEFAULT_DESCRIPTION,
  maxLength: number = 160,
): string {
  const clean = raw ? stripMarkdown(raw) : "";
  if (!clean) return fallback;
  if (clean.length <= maxLength) return clean;
  const sliced = clean.slice(0, maxLength - 1);
  const lastSpace = sliced.lastIndexOf(" ");
  const cut = lastSpace > maxLength * 0.6 ? sliced.slice(0, lastSpace) : sliced;
  return `${cut.replace(/[.,;:!?\s-]+$/, "")}…`;
}

/**
 * Resolves a validated absolute share image URL, falling back to the default
 * site logo when the candidate is missing or uses a disallowed scheme.
 */
export function resolveOgImage(candidate?: string | null): string {
  return safeExternalUrl(candidate) ?? DEFAULT_OG_IMAGE;
}

/**
 * Builds consistent Open Graph, Twitter Card, and canonical Metadata using
 * `|` separators throughout all page titles.
 */
export function buildPageMetadata({
  title,
  absoluteTitle,
  description = DEFAULT_DESCRIPTION,
  path,
  image,
  type = "website",
  noIndex = false,
}: {
  title?: string;
  absoluteTitle?: string;
  description?: string;
  path: string;
  image?: string | null;
  type?: "website" | "article" | "profile";
  noIndex?: boolean;
}): Metadata {
  const resolvedTitle = absoluteTitle ?? title ?? DEFAULT_TITLE;
  const fullSocialTitle = absoluteTitle
    ? absoluteTitle
    : title
      ? `${title} | ${SITE_NAME}`
      : DEFAULT_TITLE;
  const resolvedImage = resolveOgImage(image);
  const normalizedPath = path.startsWith("/") ? path : `/${path}`;

  return {
    title: absoluteTitle ? { absolute: absoluteTitle } : resolvedTitle,
    description,
    alternates: {
      canonical: normalizedPath,
    },
    openGraph: {
      title: fullSocialTitle,
      description,
      url: normalizedPath,
      siteName: SITE_NAME,
      locale: "en_US",
      type,
      images: [{ url: resolvedImage, alt: fullSocialTitle }],
    },
    twitter: {
      card: "summary_large_image",
      title: fullSocialTitle,
      description,
      images: [resolvedImage],
    },
    ...(noIndex
      ? {
          robots: {
            index: false,
            follow: false,
          },
        }
      : {}),
  };
}
