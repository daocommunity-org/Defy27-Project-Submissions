"use client";

import type { ReactNode } from "react";
import {
  Building2,
  FileCode2,
  KeyRound,
  LayoutGrid,
  UserRound,
  Users,
} from "lucide-react";

import {
  StaffShell,
  type StaffNavItem,
} from "@/components/layout/staff-shell";

const OC_NAV: StaffNavItem[] = [
  { href: "/oc", label: "Overview", icon: LayoutGrid, exact: true },
  { href: "/oc/access", label: "Access", icon: KeyRound },
  { href: "/oc/sponsors", label: "Sponsors", icon: Building2 },
  { href: "/oc/teams", label: "Teams", icon: Users },
  { href: "/oc/projects", label: "Projects", icon: FileCode2 },
  { href: "/oc/profile", label: "Profile", icon: UserRound },
];

export function OcShell({ children }: { children: ReactNode }) {
  return (
    <StaffShell
      expectedRole="OC"
      badgeLabel="Organizer"
      homeHref="/oc"
      navLabel="Organizer navigation"
      navItems={OC_NAV}
    >
      {children}
    </StaffShell>
  );
}
