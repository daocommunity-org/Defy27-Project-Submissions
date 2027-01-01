import type { ReactNode } from "react";

import { OcShell } from "@/components/layout/oc-shell";

export default function OcLayout({ children }: { children: ReactNode }) {
  return <OcShell>{children}</OcShell>;
}
