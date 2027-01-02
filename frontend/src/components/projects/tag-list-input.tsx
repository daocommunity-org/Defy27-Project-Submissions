"use client";

import { useState, type ClipboardEvent, type KeyboardEvent } from "react";
import { Plus, X } from "lucide-react";

import { Button } from "@/components/ui/button";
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
  hint?: string;
  mono?: boolean;
  splitOnComma?: boolean;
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
  hint,
  mono = false,
  splitOnComma = true,
}: TagListInputProps) {
  const [draft, setDraft] = useState("");
  const [notice, setNotice] = useState<string | null>(null);

  const appendTags = (rawItems: string[]) => {
    setNotice(null);
    const next = [...values];
    let duplicateFound = false;
    for (const raw of rawItems) {
      const trimmed = raw.trim();
      if (!trimmed) continue;
      if (next.length >= maxItems || trimmed.length > maxLength) continue;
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
    if (duplicateFound && next.length === values.length) {
      setNotice("Already added");
    }
    setDraft("");
  };

  const addTag = () => {
    appendTags(splitOnComma ? draft.split(",") : [draft]);
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" || (splitOnComma && e.key === ",")) {
      e.preventDefault();
      addTag();
    }
  };

  const handlePaste = (e: ClipboardEvent<HTMLInputElement>) => {
    if (!splitOnComma) return;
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
    <div className="space-y-2">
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
          placeholder={placeholder}
          className={mono ? "font-mono text-xs" : undefined}
          onChange={(e) => {
            setNotice(null);
            setDraft(e.target.value);
          }}
          onKeyDown={handleKeyDown}
          onPaste={handlePaste}
        />
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={
            disabled || values.length >= maxItems || draft.trim().length === 0
          }
          onClick={addTag}
          className="h-9 shrink-0"
        >
          <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
          <span>Add</span>
        </Button>
      </div>

      {values.length > 0 && (
        <ul className="flex flex-wrap gap-1.5 pt-1">
          {values.map((item) => (
            <li
              key={item}
              className="inline-flex items-center gap-1.5 rounded-sm border border-border bg-card px-2 py-1 text-xs text-foreground"
            >
              <span className={mono ? "font-mono break-all" : undefined}>
                {item}
              </span>
              {!disabled && (
                <button
                  type="button"
                  aria-label={`Remove ${item}`}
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

      {notice && !error && (
        <p className="text-xs text-warning">{notice}</p>
      )}
      {hint && !error && !notice && (
        <p className="text-xs text-muted-foreground">{hint}</p>
      )}
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      )}
    </div>
  );
}
