"use client";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import type { ProjectDraftState } from "@/components/projects/draft-state";

interface BasicsStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

export function BasicsStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: BasicsStepProps) {
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">Basics and story</h2>
        <p className="text-sm text-muted-foreground">
          Explain what you built, the problem it solves, and how your team put it together
        </p>
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor="project-name">Project name</Label>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            {draft.name.length}/80
          </span>
        </div>
        <Input
          id="project-name"
          maxLength={80}
          disabled={disabled}
          value={draft.name}
          aria-invalid={Boolean(fieldError("name"))}
          placeholder="ZeroSlip Vault"
          onChange={(e) => onChange({ name: e.target.value })}
        />
        {!fieldError("name") && (
          <p className="text-xs text-muted-foreground">
            At least 3 characters required to submit
          </p>
        )}
        {fieldError("name") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("name")}
          </p>
        )}
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor="project-tagline">Tagline</Label>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            {draft.tagline.length}/140
          </span>
        </div>
        <Input
          id="project-tagline"
          maxLength={140}
          disabled={disabled}
          value={draft.tagline}
          aria-invalid={Boolean(fieldError("tagline"))}
          placeholder="Intent-based cross-chain liquidity routing with verifiable proofs"
          onChange={(e) => onChange({ tagline: e.target.value })}
        />
        {fieldError("tagline") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("tagline")}
          </p>
        )}
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor="project-description">Description</Label>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            Markdown · {draft.description.length}/20000
          </span>
        </div>
        <Textarea
          id="project-description"
          rows={6}
          maxLength={20000}
          disabled={disabled}
          value={draft.description}
          aria-invalid={Boolean(fieldError("description"))}
          placeholder="Describe the problem, your solution, and who benefits from it"
          onChange={(e) => onChange({ description: e.target.value })}
        />
        {fieldError("description") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("description")}
          </p>
        )}
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor="project-how-its-made">How it was built</Label>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            Markdown · {draft.howItsMade.length}/20000
          </span>
        </div>
        <Textarea
          id="project-how-its-made"
          rows={6}
          maxLength={20000}
          disabled={disabled}
          value={draft.howItsMade}
          aria-invalid={Boolean(fieldError("howItsMade"))}
          placeholder="Walk through your architecture, key trade-offs, and notable engineering decisions"
          onChange={(e) => onChange({ howItsMade: e.target.value })}
        />
        {fieldError("howItsMade") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("howItsMade")}
          </p>
        )}
      </div>
    </div>
  );
}
