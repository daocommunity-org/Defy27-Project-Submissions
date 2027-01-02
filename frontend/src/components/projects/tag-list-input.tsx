"use client";

import { useState, type ClipboardEvent, type KeyboardEvent } from "react";
import { X } from "lucide-react";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface TagListInputProps {
  id: string;
  label: string;
  placeholder: string;
  values: string[];
  onChange: (next: string[]) => void;
  maxItems: number;
  maxLength: number;
  disabled?: boolean;
  error?: string;
}

export function TagListInput({
  id,
  label,
  placeholder,
  values,
  onChange,
  maxItems,
  maxLength,
  disabled = false,
  error,
}: TagListInputProps) {
  const [draft, setDraft] = useState("");
  const [notice, setNotice] = useState<string | null>(null);

  const appendTags = (rawItems: string[]) => {
    setNotice(null);
    const next = [...values];
    let duplicateFound = false;
    let skipped = false;
    for (const raw of rawItems) {
      const trimmed = raw.trim();
      if (!trimmed) continue;
      if (next.length >= maxItems || trimmed.length > maxLength) {
        skipped = true;
        continue;
      }
      const exists = next.some(
        (item) => item.toLowerCase() === trimmed.toLowerCase(),
      );
      if (exists) {
        duplicateFound = true;
        continue;
      }
      next.push(trimmed);
    }
    if (next.length !== values.length) {
      onChange(next);
    }
    if (skipped)
      setNotice(`Use up to ${maxItems} items of ${maxLength} characters each.`);
    else if (duplicateFound && next.length === values.length) {
      setNotice("Already added");
    }
    setDraft("");
  };

  const addTag = () => {
    appendTags(draft.split(","));
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing) return;
    if (e.key === "Enter" || e.key === ",") {
      e.preventDefault();
      addTag();
    }
  };

  const handlePaste = (e: ClipboardEvent<HTMLInputElement>) => {
    const pasted = e.clipboardData.getData("text");
    if (!pasted.includes(",")) return;
    e.preventDefault();
    const target = e.currentTarget;
    const start = target.selectionStart ?? draft.length;
    const end = target.selectionEnd ?? draft.length;
    const combined = `${draft.slice(0, start)}${pasted}${draft.slice(end)}`;
    appendTags(combined.split(","));
  };

  return (
    <div className="min-w-0 space-y-2">
      <div className="flex items-center justify-between gap-2">
        <Label htmlFor={id} className="text-sm font-medium text-foreground">
          {label}
        </Label>
        <span className="font-mono text-xs text-muted-foreground tabular-nums">
          {values.length}/{maxItems}
        </span>
      </div>

      <div className="flex gap-2">
        <Input
          id={id}
          value={draft}
          maxLength={maxLength}
          disabled={disabled || values.length >= maxItems}
          placeholder={
            values.length
              ? values.length >= maxItems
                ? "Limit reached"
                : "Add another"
              : placeholder
          }
          onChange={(e) => {
            setNotice(null);
            setDraft(e.target.value);
          }}
          aria-invalid={!!error}
          onBlur={() => {
            if (!disabled && draft.trim()) addTag();
          }}
          onKeyDown={handleKeyDown}
          onPaste={handlePaste}
        />
      </div>

      {values.length > 0 && (
        <ul className="flex flex-wrap gap-1.5 pt-1">
          {values.map((item) => (
            <li
              key={item}
              className="inline-flex max-w-full items-center gap-1.5 wrap-anywhere rounded-sm border border-border bg-card px-2 py-1 text-xs text-foreground"
            >
              <span>{item}</span>
              {!disabled && (
                <button
                  type="button"
                  aria-label={`Remove ${item}`}
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() =>
                    onChange(values.filter((existing) => existing !== item))
                  }
                  className="text-muted-foreground transition-colors hover:text-destructive"
                >
                  <X className="size-3" strokeWidth={1.5} aria-hidden="true" />
                </button>
              )}
            </li>
          ))}
        </ul>
      )}

      {notice && !error && <p className="text-xs text-warning">{notice}</p>}
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      )}
    </div>
  );
}
