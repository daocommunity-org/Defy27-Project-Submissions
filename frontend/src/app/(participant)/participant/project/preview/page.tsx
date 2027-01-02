import type { Metadata } from "next";

import { SubmittedPreviewView } from "@/components/projects/submitted-preview-view";

export const metadata: Metadata = {
  title: "Showcase preview",
};

export default function ParticipantProjectPreviewPage() {
  return <SubmittedPreviewView />;
}
