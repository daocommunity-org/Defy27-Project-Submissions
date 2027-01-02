import { Plus, X } from "lucide-react";
import type { DraftSponsorApp } from "@/components/projects/draft-state";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SimpleSelect } from "@/components/ui/simple-select";
import { Textarea } from "@/components/ui/textarea";

const ratings = Array.from({ length: 10 }, (_, i) => ({
  value: String(i + 1),
  label: `${i + 1} / 10`,
}));

export function SponsorApplicationFields({
  app,
  index,
  disabled,
  update,
  fieldError,
}: {
  app: DraftSponsorApp;
  index: number;
  disabled: boolean;
  update: (patch: Partial<DraftSponsorApp>) => void;
  fieldError: (path: string) => string | undefined;
}) {
  const prefix = `sponsorApplications[${index}]`;
  const links = app.codeReferenceUrls.length ? app.codeReferenceUrls : [""];
  const explanation = fieldError(`${prefix}.integrationExplanation`);
  const linkError = fieldError(`${prefix}.codeReferenceUrls`);
  const rating = fieldError(`${prefix}.feedbackRating`);
  const feedback = fieldError(`${prefix}.feedbackComment`);
  return (
    <>
      <div className="space-y-2">
        <Label htmlFor={`integration-${index}`}>How did you use it?</Label>
        <Textarea
          className="min-h-24! max-h-64"
          id={`integration-${index}`}
          maxLength={5000}
          disabled={disabled}
          value={app.integrationExplanation}
          placeholder="Describe the feature you built and where it uses the sponsor’s tools."
          aria-invalid={!!explanation}
          onChange={(e) => update({ integrationExplanation: e.target.value })}
        />
        {explanation && (
          <p role="alert" className="text-xs text-destructive">
            {explanation}
          </p>
        )}
      </div>
      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor={`code-${index}-0`}>Code links</Label>
          {!disabled && links.length < 5 && (
            <Button
              variant="ghost"
              size="sm"
              className="text-muted-foreground"
              disabled={links.some((link) => !link.trim())}
              onClick={() => update({ codeReferenceUrls: [...links, ""] })}
            >
              <Plus aria-hidden strokeWidth={1.5} />
              Add link
            </Button>
          )}
        </div>
        {links.map((link, i) => (
          <div className="flex items-center gap-2" key={i}>
            <Input
              id={`code-${index}-${i}`}
              type="url"
              aria-label={`Code link ${i + 1}`}
              placeholder="https://github.com/…/blob/main/…"
              maxLength={2048}
              value={link}
              disabled={disabled}
              aria-invalid={!!fieldError(`${prefix}.codeReferenceUrls[${i}]`)}
              onChange={(e) =>
                update({
                  codeReferenceUrls: links.map((url, n) =>
                    i === n ? e.target.value : url,
                  ),
                })
              }
            />
            {!disabled && links.length > 1 && (
              <Button
                size="icon-sm"
                variant="ghost"
                aria-label={`Remove code link ${i + 1}`}
                onClick={() =>
                  update({ codeReferenceUrls: links.filter((_, n) => n !== i) })
                }
              >
                <X aria-hidden strokeWidth={1.5} />
              </Button>
            )}
          </div>
        ))}
        {linkError && (
          <p className="text-xs text-destructive" role="alert">
            {linkError}
          </p>
        )}
      </div>
      <div className="grid items-start gap-5 @lg:grid-cols-[11rem_minmax(0,1fr)]">
        <div className="space-y-2">
          <Label htmlFor={`rating-${index}`}>Developer experience</Label>
          <SimpleSelect
            id={`rating-${index}`}
            ariaLabel="Developer experience"
            className="w-full"
            options={ratings}
            placeholder="Rate out of 10"
            disabled={disabled}
            value={app.feedbackRating?.toString() ?? ""}
            onValueChange={(v) =>
              update({ feedbackRating: v ? Number(v) : null })
            }
          />
          {rating && (
            <p role="alert" className="text-xs text-destructive">
              {rating}
            </p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor={`feedback-${index}`}>Product feedback</Label>
          <Textarea
            className="min-h-24! max-h-64"
            id={`feedback-${index}`}
            maxLength={2000}
            disabled={disabled}
            value={app.feedbackComment}
            placeholder="What worked well? What slowed you down?"
            aria-invalid={!!feedback}
            onChange={(e) => update({ feedbackComment: e.target.value })}
          />
          {feedback && (
            <p role="alert" className="text-xs text-destructive">
              {feedback}
            </p>
          )}
        </div>
      </div>
    </>
  );
}
