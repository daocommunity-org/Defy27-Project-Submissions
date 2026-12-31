import { Suspense } from "react";

import { GoogleLoginCard } from "@/components/auth/google-login-card";
import { Card, CardContent, CardHeader } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

function LoginFallback() {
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

export default function LoginPage() {
  return (
    <main className="flex min-h-screen items-center justify-center bg-background px-4 py-12 text-foreground">
      <Suspense fallback={<LoginFallback />}>
        <GoogleLoginCard />
      </Suspense>
    </main>
  );
}
