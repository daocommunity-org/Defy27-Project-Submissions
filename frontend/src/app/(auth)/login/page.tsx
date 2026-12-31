import { Suspense } from "react";

import { GoogleLoginCard } from "@/components/auth/google-login-card";
import { LoginCardSkeleton } from "@/components/auth/login-card-skeleton";

export default function LoginPage() {
  return (
    <Suspense fallback={<LoginCardSkeleton />}>
      <GoogleLoginCard />
    </Suspense>
  );
}
