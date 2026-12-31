import { SessionPortalShell } from "@/components/auth/session-portal-shell";

export default function AdminPage() {
  return <SessionPortalShell expectedRole="ADMIN" title="Admin Console" />;
}
