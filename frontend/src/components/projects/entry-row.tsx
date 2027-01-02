import { useId, useState, type ReactNode } from "react";
import { ChevronDown, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

interface EntryRowProps {
  name: string;
  expanded: boolean;
  toggle: () => void;
  onRemove?: () => void;
  error?: string;
  children: ReactNode;
}

export function EntryRow({
  name,
  expanded,
  toggle,
  onRemove,
  error,
  children,
}: EntryRowProps) {
  const id = useId();
  const [confirm, setConfirm] = useState(false);
  return (
    <section className="min-w-0 border-t border-border">
      <div className="flex items-center gap-3 py-2">
        <button
          type="button"
          aria-expanded={expanded}
          aria-controls={id}
          onClick={toggle}
          className="flex min-h-10 min-w-0 flex-1 items-center gap-2 text-left text-sm font-medium wrap-anywhere hover:text-primary focus-visible:outline-ring"
        >
          <ChevronDown
            className={
              expanded ? "size-4 shrink-0" : "size-4 shrink-0 -rotate-90"
            }
            strokeWidth={1.5}
            aria-hidden
          />
          {name}
        </button>
        {onRemove && (
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label={`Remove ${name}`}
            onClick={() => setConfirm(true)}
            className="text-muted-foreground hover:text-destructive"
          >
            <Trash2 aria-hidden strokeWidth={1.5} />
          </Button>
        )}
      </div>
      {error && !expanded && (
        <p role="alert" className="pb-3 text-xs text-destructive">
          {error}
        </p>
      )}
      <div id={id} hidden={!expanded} className="space-y-5 pb-6 pt-2">
        {children}
      </div>
      <Dialog open={confirm} onOpenChange={setConfirm}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle className="pr-6 wrap-anywhere">
              Remove {name}?
            </DialogTitle>
            <DialogDescription>
              This removes the entry and all its details from your draft.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setConfirm(false)}>
              Cancel
            </Button>
            <Button
              variant="destructive"
              disabled={!onRemove}
              onClick={() => {
                setConfirm(false);
                onRemove?.();
              }}
            >
              Remove
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
