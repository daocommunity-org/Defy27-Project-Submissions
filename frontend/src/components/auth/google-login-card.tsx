"use client";

import { useEffect, useState } from "react";
import Image from "next/image";
import { useRouter, useSearchParams } from "next/navigation";
import { AlertCircle, Loader2 } from "lucide-react";

import { LoginCardSkeleton } from "@/components/auth/login-card-skeleton";
import { Button } from "@/components/ui/button";
import { useMe } from "@/hooks/queries/use-me";
import { googleLoginUrl } from "@/lib/api/auth";
import { roleDashboardPath } from "@/types/api/common";

const ERROR_MESSAGES: Record<string, string> = {
  ACCESS_DENIED:
    "This Google account is not registered for Defy '27. Contact the organizers if you need access.",
  LOGIN_FAILED: "Sign-in did not complete. Please try again.",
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
  const { data: me, error, isPending } = useMe();
  const [redirecting, setRedirecting] = useState(false);

  useEffect(() => {
    if (me) {
      router.replace(roleDashboardPath(me.role));
    }
  }, [me, router]);

  function handleContinueWithGoogle() {
    if (redirecting) return;
    setRedirecting(true);
    window.location.assign(googleLoginUrl());
  }

  if (isPending || me) {
    return <LoginCardSkeleton />;
  }

  const statusNotice =
    error && error.status !== 401
      ? error.status === 429 && error.retryAfterSecs
        ? `${error.message} Try again in ${error.retryAfterSecs}s`
        : error.message
      : null;

  return (
    <div className="w-full space-y-6">
      <div className="space-y-2">
        <Image
          src="/defy27-log.png"
          alt="Defy '27"
          width={40}
          height={40}
          priority
          className="mb-3 size-10 object-contain"
        />
        <h2 className="text-2xl font-medium tracking-tight text-foreground">
          Sign in
        </h2>
        <p className="text-sm text-muted-foreground">
          Continue with your registered Google account
        </p>
      </div>

      {errorMessage && (
        <div
          role="alert"
          className="flex items-start gap-2 rounded-sm border border-destructive/60 bg-card p-4 text-sm text-destructive"
        >
          <AlertCircle
            className="mt-0.5 size-4 shrink-0"
            strokeWidth={1.5}
            aria-hidden="true"
          />
          <span>{errorMessage}</span>
        </div>
      )}

      {statusNotice && !errorMessage && (
        <div
          role="alert"
          className="flex items-start gap-2 rounded-sm border border-border bg-card p-4 text-sm text-muted-foreground"
        >
          <AlertCircle
            className="mt-0.5 size-4 shrink-0 text-muted-foreground"
            strokeWidth={1.5}
            aria-hidden="true"
          />
          <span>{statusNotice}</span>
        </div>
      )}

      <Button
        type="button"
        size="lg"
        disabled={redirecting}
        aria-busy={redirecting}
        onClick={handleContinueWithGoogle}
        className="h-11 w-full gap-2 rounded-sm bg-primary text-sm font-medium text-primary-foreground shadow-[3px_3px_0_0_var(--accent)] transition-[background-color,transform] hover:bg-primary/90 active:translate-x-[1px] active:translate-y-[1px]"
      >
        {redirecting ? (
          <Loader2
            className="size-4 shrink-0 animate-spin"
            strokeWidth={1.5}
            aria-hidden="true"
          />
        ) : (
          <GoogleMark />
        )}
        <span>Continue with Google</span>
      </Button>
    </div>
  );
}
