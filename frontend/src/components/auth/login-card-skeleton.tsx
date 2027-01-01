import { Skeleton } from "@/components/ui/skeleton";

export function LoginCardSkeleton() {
  return (
    <div aria-busy="true" aria-label="Checking your account">
      <Skeleton className="h-[clamp(2.2rem,4.4vw,3.575rem)] w-4/5 bg-foreground/10" />
      <Skeleton className="mt-4 h-5 w-full bg-foreground/10" />
      <Skeleton className="mt-3 h-5 w-2/3 bg-foreground/10" />
      <Skeleton className="mt-9 h-14 w-full rounded-full bg-foreground/10" />
      <Skeleton className="mx-auto mt-7 h-5 w-36 bg-foreground/10" />
    </div>
  );
}
