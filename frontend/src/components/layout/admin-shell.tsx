"use client";

import type { ReactNode } from "react";
import {
  Building2,
  CalendarClock,
  FileCode2,
  KeyRound,
  LayoutGrid,
  Trophy,
  UserRound,
  Users,
} from "lucide-react";

import {
  StaffShell,
  type StaffNavItem,
} from "@/components/layout/staff-shell";

const ADMIN_NAV: StaffNavItem[] = [
  { href: "/admin", label: "Overview", icon: LayoutGrid, exact: true },
  { href: "/admin/event", label: "Event", icon: CalendarClock },
  { href: "/admin/access", label: "Access", icon: KeyRound },
  { href: "/admin/sponsors", label: "Sponsors", icon: Building2 },
  { href: "/admin/tracks", label: "Tracks & prizes", icon: Trophy },
  { href: "/admin/teams", label: "Teams", icon: Users },
  { href: "/admin/projects", label: "Projects", icon: FileCode2 },
  { href: "/admin/profile", label: "Profile", icon: UserRound },
];

export function AdminShell({ children }: { children: ReactNode }) {
  return (
    <StaffShell
      expectedRole="ADMIN"
      badgeLabel="Admin"
      homeHref="/admin"
      navLabel="Admin navigation"
      navItems={ADMIN_NAV}
    >
      {children}
    </StaffShell>
  );
}
