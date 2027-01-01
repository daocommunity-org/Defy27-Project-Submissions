"use client";

import { ChevronLeft, ChevronRight } from "lucide-react";

import { Button } from "@/components/ui/button";
import type { PaginationDto } from "@/types/api/common";

interface PaginationBarProps {
  pagination: PaginationDto;
  onPageChange: (nextPage: number) => void;
  disabled?: boolean;
}

export function PaginationBar({
  pagination,
  onPageChange,
  disabled = false,
}: PaginationBarProps) {
  const { page, limit, totalItems, totalPages, hasNext, hasPrevious } =
    pagination;

  if (totalItems === 0) {
    return null;
  }

  const start = (page - 1) * limit + 1;
  const end = Math.min(page * limit, totalItems);

  return (
    <div
      data-slot="pagination"
      className="flex flex-wrap items-center justify-between gap-4 border-t border-border pt-4"
    >
      <p className="font-mono text-xs text-muted-foreground tabular-nums">
        Showing {start}–{end} of {totalItems}
      </p>

      <div
        className="flex max-w-full flex-wrap items-center gap-2"
        aria-busy={disabled}
      >
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled || !hasPrevious}
          onClick={() => onPageChange(page - 1)}
        >
          <ChevronLeft
            className="size-4"
            strokeWidth={1.5}
            aria-hidden="true"
          />
          <span>Previous</span>
        </Button>

        <span className="px-1 font-mono text-xs text-muted-foreground tabular-nums">
          {page} / {Math.max(1, totalPages)}
        </span>

        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled || !hasNext}
          onClick={() => onPageChange(page + 1)}
        >
          <span>Next</span>
          <ChevronRight
            className="size-4"
            strokeWidth={1.5}
            aria-hidden="true"
          />
        </Button>
      </div>
    </div>
  );
}
