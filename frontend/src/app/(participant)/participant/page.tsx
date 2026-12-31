import { SessionPortalShell } from "@/components/auth/session-portal-shell";

export default function ParticipantPage() {
  return (
    <SessionPortalShell
      expectedRole="PARTICIPANT"
      title="Participant Portal"
    />
  );
}
