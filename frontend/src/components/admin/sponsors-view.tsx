"use client";

import { useState, type FormEvent } from "react";
import { Building2, ExternalLink, Loader2, Plus, Search } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { ImageUploadField } from "@/components/projects/image-upload-field";
import { SponsorSocialLinks } from "@/components/public/sponsor-social-links";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  Sheet,
  SheetBody,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { ListLoading } from "./list-loading";
import { Textarea } from "@/components/ui/textarea";
import {
  useCreateAdminSponsor,
  useUpdateAdminSponsor,
} from "@/hooks/mutations/use-admin-sponsor-mutations";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
import { useAdminSponsors } from "@/hooks/queries/use-admin-sponsors";
import { stripMarkdown } from "@/lib/markdown";
import { nullableTrim, safeExternalUrl } from "@/lib/url";
import type { SponsorDto } from "@/types/api/admin";

interface SponsorModalProps {
  open: boolean;
  editing: SponsorDto | null;
  onClose: () => void;
}

function SponsorModalForm({
  editing,
  onClose,
  onBusyChange,
}: {
  editing: SponsorDto | null;
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
}) {
  const createMutation = useCreateAdminSponsor();
  const updateMutation = useUpdateAdminSponsor();
  const uploadLogoMutation = useUploadImage();

  const [name, setName] = useState(editing?.name ?? "");
  const [logoUrl, setLogoUrl] = useState(editing?.logoUrl ?? "");
  const [stagedLogoFile, setStagedLogoFile] = useState<File | null>(null);
  const [logoUploadError, setLogoUploadError] = useState<string | null>(null);
  const [websiteUrl, setWebsiteUrl] = useState(editing?.websiteUrl ?? "");
  const [description, setDescription] = useState(editing?.description ?? "");
  const [xUrl, setXUrl] = useState(editing?.xUrl ?? "");
  const [linkedinUrl, setLinkedinUrl] = useState(editing?.linkedinUrl ?? "");
  const [instagramUrl, setInstagramUrl] = useState(
    editing?.instagramUrl ?? "",
  );
  const [githubUrl, setGithubUrl] = useState(editing?.githubUrl ?? "");
  const [discordUrl, setDiscordUrl] = useState(editing?.discordUrl ?? "");
  const [telegramUrl, setTelegramUrl] = useState(editing?.telegramUrl ?? "");

  const isDirty = editing
    ? name.trim() !== editing.name ||
      stagedLogoFile !== null ||
      nullableTrim(logoUrl) !== editing.logoUrl ||
      nullableTrim(websiteUrl) !== editing.websiteUrl ||
      nullableTrim(description) !== editing.description ||
      nullableTrim(xUrl) !== editing.xUrl ||
      nullableTrim(linkedinUrl) !== editing.linkedinUrl ||
      nullableTrim(instagramUrl) !== editing.instagramUrl ||
      nullableTrim(githubUrl) !== editing.githubUrl ||
      nullableTrim(discordUrl) !== editing.discordUrl ||
      nullableTrim(telegramUrl) !== editing.telegramUrl
    : name.trim().length > 0;

  const activeError = createMutation.error ?? updateMutation.error;
  const busy =
    createMutation.isPending ||
    updateMutation.isPending ||
    uploadLogoMutation.isPending;

  const fieldError = (path: string) =>
    activeError?.fields.find((f) => f.path === path)?.message;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!name.trim() || (editing && !isDirty)) return;
    onBusyChange(true);
    setLogoUploadError(null);
    try {
      let resolvedLogoUrl = logoUrl;
      if (stagedLogoFile) {
        try {
          const uploaded = await uploadLogoMutation.mutateAsync(stagedLogoFile);
          resolvedLogoUrl = uploaded.url;
          setLogoUrl(uploaded.url);
          setStagedLogoFile(null);
        } catch (err) {
          setLogoUploadError(
            err instanceof Error ? err.message : "Logo upload failed",
          );
          return;
        }
      }

      if (editing) {
        await updateMutation.mutateAsync({
          sponsorId: editing.id,
          payload: {
            name: name.trim(),
            logoUrl: nullableTrim(resolvedLogoUrl),
            websiteUrl: nullableTrim(websiteUrl),
            description: nullableTrim(description),
            xUrl: nullableTrim(xUrl),
            linkedinUrl: nullableTrim(linkedinUrl),
            instagramUrl: nullableTrim(instagramUrl),
            githubUrl: nullableTrim(githubUrl),
            discordUrl: nullableTrim(discordUrl),
            telegramUrl: nullableTrim(telegramUrl),
          },
        });
      } else {
        await createMutation.mutateAsync({
          name: name.trim(),
          ...(resolvedLogoUrl.trim()
            ? { logoUrl: resolvedLogoUrl.trim() }
            : {}),
          ...(websiteUrl.trim() ? { websiteUrl: websiteUrl.trim() } : {}),
          ...(description.trim() ? { description: description.trim() } : {}),
          ...(xUrl.trim() ? { xUrl: xUrl.trim() } : {}),
          ...(linkedinUrl.trim() ? { linkedinUrl: linkedinUrl.trim() } : {}),
          ...(instagramUrl.trim() ? { instagramUrl: instagramUrl.trim() } : {}),
          ...(githubUrl.trim() ? { githubUrl: githubUrl.trim() } : {}),
          ...(discordUrl.trim() ? { discordUrl: discordUrl.trim() } : {}),
          ...(telegramUrl.trim() ? { telegramUrl: telegramUrl.trim() } : {}),
        });
      }
      onClose();
    } catch {
      // Kept open with inline error
    } finally {
      onBusyChange(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="flex min-h-0 flex-1 flex-col">
      <SheetHeader>
        <SheetTitle>
          {editing ? "Edit sponsor organization" : "Add sponsor organization"}
        </SheetTitle>
        <SheetDescription>
          {editing
            ? "Update organization details shown on tracks and sponsor listings."
            : "Create a sponsor organization before adding sponsor accounts or tracks."}
        </SheetDescription>
      </SheetHeader>

      <SheetBody className="space-y-5">

      <ImageUploadField
        id="sponsor-logo-upload"
        label="Logo"
        value={logoUrl}
        onChange={setLogoUrl}
        stagedFile={stagedLogoFile}
        onFileSelect={(file) => {
          setLogoUploadError(null);
          setStagedLogoFile(file);
        }}
        disabled={busy}
        previewAspect="square"
        error={logoUploadError ?? fieldError("logoUrl")}
      />

      <div className="space-y-2">
        <Label htmlFor="sponsor-name">Organization name</Label>
        <Input
          id="sponsor-name"
          required
          maxLength={120}
          value={name}
          aria-invalid={Boolean(fieldError("name"))}
          placeholder="Base"
          onChange={(e) => setName(e.target.value)}
        />
        {fieldError("name") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("name")}
          </p>
        )}
      </div>

      <div className="space-y-2">
        <Label htmlFor="sponsor-website">
          Website URL{" "}
          <span className="font-normal text-muted-foreground">(optional)</span>
        </Label>
        <Input
          id="sponsor-website"
          type="url"
          maxLength={2048}
          value={websiteUrl}
          aria-invalid={Boolean(fieldError("websiteUrl"))}
          placeholder="https://..."
          onChange={(e) => setWebsiteUrl(e.target.value)}
        />
        {fieldError("websiteUrl") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("websiteUrl")}
          </p>
        )}
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <Label htmlFor="sponsor-description">
            Description{" "}
            <span className="font-normal text-muted-foreground">
              (optional, Markdown)
            </span>
          </Label>
          <span className="font-mono text-xs tabular-nums text-muted-foreground">
            {description.length}/2000
          </span>
        </div>
        <Tabs defaultValue="write" className="w-full">
          <TabsList>
            <TabsTrigger value="write">Write</TabsTrigger>
            <TabsTrigger value="preview">Preview</TabsTrigger>
          </TabsList>
          <TabsContent value="write" className="pt-2">
            <Textarea
              id="sponsor-description"
              rows={6}
              maxLength={2000}
              value={description}
              aria-invalid={Boolean(fieldError("description"))}
              placeholder="Supports Markdown headings, bold text, links, and lists."
              onChange={(e) => setDescription(e.target.value)}
            />
          </TabsContent>
          <TabsContent
            value="preview"
            className="min-h-36 rounded-xl border border-border bg-card/60 p-4"
          >
            {description.trim() ? (
              <MarkdownProse content={description} className="text-sm leading-6" />
            ) : (
              <p className="text-sm text-muted-foreground">
                Nothing to preview yet.
              </p>
            )}
          </TabsContent>
        </Tabs>
        {fieldError("description") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("description")}
          </p>
        )}
      </div>

      <div className="space-y-3">
        <p className="text-sm font-medium text-foreground">
          Social &amp; community links{" "}
          <span className="font-normal text-muted-foreground">
            (optional, https://)
          </span>
        </p>
        <div className="grid gap-3 sm:grid-cols-2">
          {[
            {
              id: "sponsor-x-url",
              path: "xUrl",
              label: "X",
              placeholder: "https://x.com/...",
              value: xUrl,
              onChange: setXUrl,
            },
            {
              id: "sponsor-linkedin-url",
              path: "linkedinUrl",
              label: "LinkedIn",
              placeholder: "https://linkedin.com/company/...",
              value: linkedinUrl,
              onChange: setLinkedinUrl,
            },
            {
              id: "sponsor-instagram-url",
              path: "instagramUrl",
              label: "Instagram",
              placeholder: "https://instagram.com/...",
              value: instagramUrl,
              onChange: setInstagramUrl,
            },
            {
              id: "sponsor-github-url",
              path: "githubUrl",
              label: "GitHub",
              placeholder: "https://github.com/...",
              value: githubUrl,
              onChange: setGithubUrl,
            },
            {
              id: "sponsor-discord-url",
              path: "discordUrl",
              label: "Discord",
              placeholder: "https://discord.gg/...",
              value: discordUrl,
              onChange: setDiscordUrl,
            },
            {
              id: "sponsor-telegram-url",
              path: "telegramUrl",
              label: "Telegram",
              placeholder: "https://t.me/...",
              value: telegramUrl,
              onChange: setTelegramUrl,
            },
          ].map((field) => (
            <div key={field.id} className="space-y-1.5">
              <Label htmlFor={field.id}>{field.label}</Label>
              <Input
                id={field.id}
                type="url"
                maxLength={2048}
                value={field.value}
                aria-invalid={Boolean(fieldError(field.path))}
                placeholder={field.placeholder}
                onChange={(e) => field.onChange(e.target.value)}
              />
              {fieldError(field.path) && (
                <p role="alert" className="text-xs text-destructive">
                  {fieldError(field.path)}
                </p>
              )}
            </div>
          ))}
        </div>
      </div>

      {activeError && (
        <Alert variant="destructive">
          <AlertDescription>{activeError.message}</AlertDescription>
        </Alert>
      )}
      </SheetBody>

      <SheetFooter>
        <Button type="button" variant="ghost" disabled={busy} onClick={onClose}>
          Cancel
        </Button>
        <Button
          type="submit"
          disabled={busy || !name.trim() || (editing !== null && !isDirty)}
          aria-busy={busy}
        >
          {busy && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>{editing ? "Save sponsor" : "Create sponsor"}</span>
        </Button>
      </SheetFooter>
    </form>
  );
}

function SponsorModal({ open, editing, onClose }: SponsorModalProps) {
  const [busy, setBusy] = useState(false);
  return (
    <Sheet
      open={open}
      onOpenChange={(next) => {
        if (!next && !busy) onClose();
      }}
    >
      <SheetContent className="sm:max-w-2xl">
        <SponsorModalForm
          key={editing?.id ?? "new-sponsor"}
          editing={editing}
          onClose={onClose}
          onBusyChange={setBusy}
        />
      </SheetContent>
    </Sheet>
  );
}

export function AdminSponsorsView({
  mode = "ADMIN",
  index = "04",
}: {
  mode?: "ADMIN" | "OC";
  index?: string;
}) {
  const isAdmin = mode === "ADMIN";
  const [search, setSearch] = useState("");
  const [page, setPage] = useState(1);
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<SponsorDto | null>(null);

  const sponsorsQuery = useAdminSponsors({ q: search, page, limit: 25 });

  const hasFilters = search.length > 0;
  return (
    <div>
      <PageHeader
        index={index}
        title="Sponsors"
        description={
          isAdmin
            ? "Create and manage sponsor organizations"
            : "Find an organization before inviting a sponsor."
        }
        actions={
          isAdmin ? (
            <Button
              type="button"
              onClick={() => {
                setEditing(null);
                setModalOpen(true);
              }}
            >
              <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Add sponsor</span>
            </Button>
          ) : undefined
        }
      />

      <main className="space-y-6">
        <div className="staff-filters">
          <div className="relative w-full max-w-sm">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <Input
              value={search}
              aria-label="Search sponsors"
              placeholder="Search sponsors"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>
          {hasFilters && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={() => {
                setSearch("");
                setPage(1);
              }}
            >
              Clear filters
            </Button>
          )}
        </div>

        {(sponsorsQuery.isPending || sponsorsQuery.isPlaceholderData) && (
          <ListLoading label="Loading sponsors" compact />
        )}
        {!sponsorsQuery.isPending && sponsorsQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {sponsorsQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={sponsorsQuery.isFetching}
              aria-busy={sponsorsQuery.isFetching}
              onClick={() => void sponsorsQuery.refetch()}
            >
              {sponsorsQuery.isFetching && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Retry</span>
            </Button>
          </div>
        )}

        {sponsorsQuery.data && !sponsorsQuery.isPlaceholderData && (
          <>
            {sponsorsQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                {hasFilters
                  ? "No results match your filters"
                  : "No sponsors yet"}
              </div>
            ) : (
              <div className="border-t border-border">
                {sponsorsQuery.data.items.map((sponsor) => {
                  const safeLogo = safeExternalUrl(sponsor.logoUrl);
                  const safeSite = safeExternalUrl(sponsor.websiteUrl);

                  return (
                    <div
                      key={sponsor.id}
                      className="flex flex-col gap-4 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between"
                    >
                      <div className="flex min-w-0 items-center gap-3.5">
                        {safeLogo ? (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={safeLogo}
                            alt={sponsor.name}
                            referrerPolicy="no-referrer"
                            className="size-10 shrink-0 rounded-lg object-cover"
                          />
                        ) : (
                          <div className="flex size-10 shrink-0 items-center justify-center rounded-sm border border-border bg-card text-muted-foreground">
                            <Building2
                              className="size-4"
                              strokeWidth={1.5}
                              aria-hidden="true"
                            />
                          </div>
                        )}
                        <div className="min-w-0">
                          <div className="flex flex-wrap items-center gap-2">
                            <p className="text-base font-medium text-foreground">
                              {sponsor.name}
                            </p>
                            {safeSite && (
                              <a
                                href={safeSite}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                              >
                                <span>Website</span>
                                <ExternalLink
                                  className="size-3"
                                  strokeWidth={1.5}
                                  aria-hidden="true"
                                />
                              </a>
                            )}
                          </div>
                            {sponsor.description && (
                              <p className="line-clamp-2 text-sm text-muted-foreground">
                                {stripMarkdown(sponsor.description)}
                              </p>
                            )}
                            <SponsorSocialLinks
                              urls={sponsor}
                              variant="inline"
                              className="mt-1.5"
                            />
                        </div>
                      </div>

                      {isAdmin && (
                        <div className="flex shrink-0 items-center gap-2">
                          <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                              setEditing(sponsor);
                              setModalOpen(true);
                            }}
                          >
                            Edit
                          </Button>
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            )}

            <PaginationBar
              pagination={sponsorsQuery.data.pagination}
              onPageChange={setPage}
              disabled={sponsorsQuery.isFetching}
            />
          </>
        )}
      </main>

      {isAdmin && (
        <SponsorModal
          open={modalOpen}
          editing={editing}
          onClose={() => setModalOpen(false)}
        />
      )}
    </div>
  );
}
