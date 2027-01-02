import { useRef } from "react";
import { Loader2, Search, X } from "lucide-react";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";

export function DirectorySearch({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <div className="relative w-full sm:max-w-sm">
      <Search
        aria-hidden
        className="pointer-events-none absolute top-1/2 left-4 z-10 size-4 -translate-y-1/2 text-foreground/80"
      />
      <Input
        ref={input}
        maxLength={200}
        value={value}
        aria-label={label}
        placeholder={label}
        onChange={(e) => onChange(e.target.value)}
        className="px-11"
      />
      {value && (
        <Button
          type="button"
          size="icon"
          variant="ghost"
          aria-label="Clear search"
          className="absolute top-1/2 right-1 w-10 -translate-y-1/2"
          onClick={() => {
            onChange("");
            input.current?.focus();
          }}
        >
          <X aria-hidden />
        </Button>
      )}
    </div>
  );
}

export function DirectoryError({
  busy,
  retry,
}: {
  busy: boolean;
  retry: () => void;
}) {
  return (
    <div role="alert" className="flex flex-wrap items-center gap-4 py-10">
      <p>We couldn’t load this information.</p>
      <Button
        type="button"
        variant="outline"
        disabled={busy}
        aria-busy={busy}
        onClick={retry}
      >
        {busy && <Loader2 aria-hidden className="animate-spin" />}Try again
      </Button>
    </div>
  );
}

export function DirectoryEmpty({
  message,
  reset,
}: {
  message: string;
  reset?: () => void;
}) {
  return (
    <div
      className="space-y-4 py-16 text-center text-muted-foreground"
      role="status"
    >
      <p>{message}</p>
      {reset && (
        <Button type="button" variant="outline" onClick={reset}>
          Clear filters
        </Button>
      )}
    </div>
  );
}
