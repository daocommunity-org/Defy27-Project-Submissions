import type { MetadataRoute } from "next";

import { SITE_URL } from "@/lib/seo/config";

export default function robots(): MetadataRoute.Robots {
  return {
    rules: [
      {
        userAgent: "*",
        allow: ["/", "/showcase", "/tracks", "/sponsors", "/users"],
        disallow: [
          "/admin",
          "/oc",
          "/sponsor",
          "/participant",
          "/login",
          "/api",
        ],
      },
    ],
    sitemap: `${SITE_URL}/sitemap.xml`,
  };
}
