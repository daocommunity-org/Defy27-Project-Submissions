import type { Metadata } from "next";
import type { ReactNode } from "react";

import { OcShell } from "@/components/layout/oc-shell";

export const metadata: Metadata = {
  title: {
    default: "OC Portal",
    template: "%s | OC | Defy '27",
  },
  robots: { index: false, follow: false },
};

export default function OcLayout({ children }: { children: ReactNode }) {
  return <OcShell>{children}</OcShell>;
}
