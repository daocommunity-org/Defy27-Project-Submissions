import type { Metadata } from "next";
import type { ReactNode } from "react";

import { SponsorShell } from "@/components/layout/sponsor-shell";

export const metadata: Metadata = {
  title: {
    default: "Sponsor Portal",
    template: "%s | Sponsor | Defy '27",
  },
  robots: { index: false, follow: false },
};

export default function SponsorLayout({ children }: { children: ReactNode }) {
  return <SponsorShell>{children}</SponsorShell>;
}
