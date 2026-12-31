import { SessionPortalShell } from "@/components/auth/session-portal-shell";

export default function SponsorPage() {
  return <SessionPortalShell expectedRole="SPONSOR" title="Sponsor Portal" />;
}
