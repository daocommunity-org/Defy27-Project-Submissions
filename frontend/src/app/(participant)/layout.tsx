import type { Metadata } from "next";
import type { ReactNode } from "react";

import { ParticipantShell } from "@/components/layout/participant-shell";

export const metadata: Metadata = {
  title: {
    default: "Participant Portal",
    template: "%s | Participant | Defy '27",
  },
  robots: { index: false, follow: false },
};

export default function ParticipantLayout({
  children,
}: {
  children: ReactNode;
}) {
  return <ParticipantShell>{children}</ParticipantShell>;
}
