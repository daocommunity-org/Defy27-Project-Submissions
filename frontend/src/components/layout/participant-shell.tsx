"use client";

import { useEffect, type ReactNode } from "react";
import { notFound, useRouter } from "next/navigation";
import { useLogout } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { WorkspaceError } from "./workspace-error";
import { WorkspaceFrame } from "./workspace-frame";
import { WorkspaceLoading } from "./workspace-loading";

export function ParticipantShell({ children }: { children: ReactNode }) {
  const router = useRouter();
  const { data: me, error, isPending, isFetching, refetch } = useMe();
  const logoutMutation = useLogout();
  useEffect(() => {
    if (error?.status === 401) {
      router.replace("/login");
    }
  }, [error, router]);

  if (error?.status === 403 || (me && me.role !== "PARTICIPANT")) {
    notFound();
  }

  if (isPending || error?.status === 401) return <WorkspaceLoading />;
  if (!me && error) {
    return (
      <WorkspaceError
        message={error.message}
        isFetching={isFetching}
        refetch={refetch}
      />
    );
  }

  if (!me) {
    return <WorkspaceLoading />;
  }

  return (
    <WorkspaceFrame
      portal="participant"
      user={me.user}
      signingOut={logoutMutation.isPending}
      signOutError={logoutMutation.error?.message}
      onResetSignOut={() => logoutMutation.reset()}
      onSignOut={() => logoutMutation.mutate()}
    >
      {children}
    </WorkspaceFrame>
  );
}
