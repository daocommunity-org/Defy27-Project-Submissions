import { publicType } from "@/components/public/type";
import type { ReactNode } from "react";

import { PublicShell } from "@/components/layout/public-shell";

export default function PublicLayout({ children }: { children: ReactNode }) {
  return (
    <div className={publicType.variable}>
      <PublicShell>{children}</PublicShell>
    </div>
  );
}
