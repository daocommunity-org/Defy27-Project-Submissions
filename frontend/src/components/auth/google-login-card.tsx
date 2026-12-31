"use client";

import { useEffect, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { AlertCircle, Terminal } from "lucide-react";

import { buttonVariants } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Skeleton } from "@/components/ui/skeleton";
import { getMe, googleLoginUrl } from "@/lib/api/auth";
import { ApiError } from "@/lib/api/error";
import { cn } from "@/lib/utils";
import { roleDashboardPath } from "@/types/api/common";

const ERROR_MESSAGES: Record<string, string> = {
  ACCESS_DENIED:
    "This Google account is not on the Defy '27 allowlist. Contact the organizers if you think this is a mistake.",
  LOGIN_FAILED:
    "Sign-in could not be completed or your login session expired. Please try again.",
};

function resolveOAuthError(errorParam: string | null): string | null {
  if (!errorParam) return null;
  if (Object.hasOwn(ERROR_MESSAGES, errorParam)) {
    return ERROR_MESSAGES[errorParam];
  }
  return ERROR_MESSAGES.LOGIN_FAILED;
}

function GoogleMark() {
  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      className="size-4 shrink-0 fill-current"
    >
      <path d="M21.35 11.1h-9.17v2.73h6.51c-.33 3.81-3.5 5.44-6.5 5.44C8.36 19.27 5 16.25 5 12c0-4.1 3.2-7.27 7.2-7.27 3.09 0 4.9 1.97 4.9 1.97L19 4.72S16.56 2 12.1 2C6.42 2 2.03 6.8 2.03 12c0 5.05 4.13 10 10.22 10 5.35 0 9.25-3.67 9.25-9.09 0-1.15-.15-1.81-.15-1.81Z" />
    </svg>
  );
}

export function GoogleLoginCard() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const errorMessage = resolveOAuthError(searchParams.get("error"));

  const [checkingSession, setCheckingSession] = useState(true);
  const [statusNotice, setStatusNotice] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    getMe()
      .then((me) => {
        if (active) {
          router.replace(roleDashboardPath(me.role));
        }
      })
      .catch((err: unknown) => {
        if (!active) return;
        if (err instanceof ApiError) {
          if (err.status !== 401) {
            setStatusNotice(
              err.status === 429 && err.retryAfterSecs
                ? `${err.message} Retry in ${err.retryAfterSecs}s.`
                : err.message,
            );
          }
        } else {
          setStatusNotice(
            "Unable to reach the authentication service. Please check your connection and try again.",
          );
        }
        setCheckingSession(false);
      });

    return () => {
      active = false;
    };
  }, [router]);

  if (checkingSession) {
    return (
      <Card className="w-full max-w-md border-border bg-card">
        <CardHeader className="space-y-3">
          <Skeleton className="h-4 w-24 bg-muted" />
          <Skeleton className="h-7 w-52 bg-muted" />
          <Skeleton className="h-4 w-64 bg-muted" />
        </CardHeader>
        <CardContent className="space-y-4">
          <Skeleton className="h-11 w-full bg-muted" />
          <Skeleton className="h-px w-full bg-border" />
          <Skeleton className="h-4 w-full bg-muted" />
        </CardContent>
      </Card>
    );
  }

  return (
    <Card className="w-full max-w-md border-border bg-card">
      <CardHeader className="space-y-2 pb-5">
        <div className="flex items-center gap-2 font-mono text-xs font-bold tracking-wider text-primary uppercase">
          <Terminal className="size-3.5" aria-hidden="true" />
          <span>Defy &apos;27</span>
        </div>
        <CardTitle className="text-2xl font-bold tracking-tight text-foreground">
          Project Submissions
        </CardTitle>
        <CardDescription className="text-sm text-muted-foreground">
          Sign in with an allowlisted Google account to access your portal.
        </CardDescription>
      </CardHeader>

      <CardContent className="space-y-5">
        {errorMessage && (
          <div
            role="alert"
            className="flex items-start gap-2.5 rounded-md border border-destructive bg-muted p-3 text-sm text-destructive"
          >
            <AlertCircle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
            <span>{errorMessage}</span>
          </div>
        )}

        {statusNotice && !errorMessage && (
          <div
            role="alert"
            className="flex items-start gap-2.5 rounded-md border border-border bg-muted p-3 text-sm text-muted-foreground"
          >
            <AlertCircle className="mt-0.5 size-4 shrink-0 text-warning" aria-hidden="true" />
            <span>{statusNotice}</span>
          </div>
        )}

        <a
          href={googleLoginUrl()}
          className={cn(
            buttonVariants({ size: "lg" }),
            "h-11 w-full gap-2.5 bg-primary font-medium text-primary-foreground hover:bg-primary/90",
          )}
        >
          <GoogleMark />
          <span>Continue with Google</span>
        </a>

        <Separator className="bg-border" />

        <p className="text-xs leading-relaxed text-muted-foreground">
          Your session routes automatically based on your allowlisted role:{" "}
          <span className="font-mono text-foreground">PARTICIPANT</span>,{" "}
          <span className="font-mono text-foreground">SPONSOR</span>,{" "}
          <span className="font-mono text-foreground">OC</span>, or{" "}
          <span className="font-mono text-foreground">ADMIN</span>.
        </p>
      </CardContent>
    </Card>
  );
}
