"use client";

import { useState, type FormEvent } from "react";
import { Check, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { ImageUploadField } from "@/components/projects/image-upload-field";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout, useLogoutAll } from "@/hooks/mutations/use-logout";
import { useUpdateMyProfile } from "@/hooks/mutations/use-update-my-profile";
import { useMyProfile } from "@/hooks/queries/use-my-profile";
import { nullableTrim } from "@/lib/url";
import type { MyProfileDto } from "@/types/api/users";

function ProfileForm({ profile }: { profile: MyProfileDto }) {
  const updateMutation = useUpdateMyProfile();
  const [displayNameOverride, setDisplayNameOverride] = useState<string | null>(
    null,
  );
  const [avatarUrlOverride, setAvatarUrlOverride] = useState<string | null>(
    null,
  );
  const [githubUrlOverride, setGithubUrlOverride] = useState<string | null>(
    null,
  );
  const [linkedinUrlOverride, setLinkedinUrlOverride] = useState<string | null>(
    null,
  );
  const [savedNotice, setSavedNotice] = useState(false);

  const displayName = displayNameOverride ?? profile.displayName;
  const avatarUrl = avatarUrlOverride ?? profile.avatarUrl ?? "";
  const githubUrl = githubUrlOverride ?? profile.githubUrl ?? "";
  const linkedinUrl = linkedinUrlOverride ?? profile.linkedinUrl ?? "";

  const isDirty =
    displayName.trim() !== profile.displayName ||
    nullableTrim(avatarUrl) !== profile.avatarUrl ||
    nullableTrim(githubUrl) !== profile.githubUrl ||
    nullableTrim(linkedinUrl) !== profile.linkedinUrl;

  const fieldError = (path: string) =>
    updateMutation.error?.fields.find((f) => f.path === path)?.message;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!isDirty) return;
    setSavedNotice(false);
    try {
      await updateMutation.mutateAsync({
        displayName: displayName.trim(),
        avatarUrl: nullableTrim(avatarUrl),
        githubUrl: nullableTrim(githubUrl),
        linkedinUrl: nullableTrim(linkedinUrl),
      });
      setDisplayNameOverride(null);
      setAvatarUrlOverride(null);
      setGithubUrlOverride(null);
      setLinkedinUrlOverride(null);
      setSavedNotice(true);
    } catch {
      // Handled via updateMutation.error
    }
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-6">
      <div className="flex items-center justify-between border-b border-border pb-4">
        <div>
          <h2 className="text-sm font-medium text-foreground">
            Builder details
          </h2>
          <p className="text-xs text-muted-foreground">
            Shown to your teammates and on your submission
          </p>
        </div>
        <span className="font-mono text-xs text-muted-foreground">
          {profile.email}
        </span>
      </div>

      <ImageUploadField
        id="profile-avatar-url"
        label="Avatar"
        value={avatarUrl}
        onChange={(url) => {
          setSavedNotice(false);
          setAvatarUrlOverride(url);
        }}
        previewAspect="square"
        error={fieldError("avatarUrl")}
        hint="Square images work best"
      />

      <div className="space-y-2">
        <Label htmlFor="profile-display-name">Display name</Label>
        <Input
          id="profile-display-name"
          required
          maxLength={100}
          value={displayName}
          aria-invalid={Boolean(fieldError("displayName"))}
          onChange={(e) => {
            setSavedNotice(false);
            setDisplayNameOverride(e.target.value);
          }}
        />
        {fieldError("displayName") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("displayName")}
          </p>
        )}
      </div>

      <div className="grid gap-6 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="profile-github-url">GitHub URL</Label>
          <Input
            id="profile-github-url"
            type="url"
            maxLength={2048}
            placeholder="https://github.com/username"
            value={githubUrl}
            aria-invalid={Boolean(fieldError("githubUrl"))}
            onChange={(e) => {
              setSavedNotice(false);
              setGithubUrlOverride(e.target.value);
            }}
          />
          {fieldError("githubUrl") && (
            <p role="alert" className="text-xs text-destructive">
              {fieldError("githubUrl")}
            </p>
          )}
        </div>

        <div className="space-y-2">
          <Label htmlFor="profile-linkedin-url">LinkedIn URL</Label>
          <Input
            id="profile-linkedin-url"
            type="url"
            maxLength={2048}
            placeholder="https://linkedin.com/in/username"
            value={linkedinUrl}
            aria-invalid={Boolean(fieldError("linkedinUrl"))}
            onChange={(e) => {
              setSavedNotice(false);
              setLinkedinUrlOverride(e.target.value);
            }}
          />
          {fieldError("linkedinUrl") && (
            <p role="alert" className="text-xs text-destructive">
              {fieldError("linkedinUrl")}
            </p>
          )}
        </div>
      </div>

      {updateMutation.error && (
        <p role="alert" className="text-sm text-destructive">
          {updateMutation.error.message}
        </p>
      )}

      <div className="flex flex-wrap items-center gap-3 border-t border-border pt-6">
        <Button
          type="submit"
          disabled={!isDirty || updateMutation.isPending || !displayName.trim()}
          aria-busy={updateMutation.isPending}
          className="shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px]"
        >
          {updateMutation.isPending && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>Save profile</span>
        </Button>
        {savedNotice && (
          <span className="inline-flex items-center gap-1.5 text-xs text-primary">
            <Check className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Saved</span>
          </span>
        )}
      </div>
    </form>
  );
}

export function ProfileView() {
  const { data: profile, error, isPending, isFetching, refetch } = useMyProfile();
  const logoutMutation = useLogout();
  const logoutAllMutation = useLogoutAll();
  const sessionBusy = logoutMutation.isPending || logoutAllMutation.isPending;

  return (
    <div>
      <PageHeader
        index="04"
        title="Profile"
        description="Update your builder details and manage active sessions"
      />

      <main className="mx-auto w-full max-w-3xl space-y-12 px-6 py-8 sm:px-10">
        {isPending && (
          <div className="space-y-6" aria-busy="true" aria-label="Loading profile">
            <Skeleton className="h-24 w-full rounded-sm bg-card" />
            <Skeleton className="h-10 w-full rounded-sm bg-card" />
            <Skeleton className="h-10 w-full rounded-sm bg-card" />
            <Skeleton className="h-10 w-full rounded-sm bg-card" />
          </div>
        )}

        {!isPending && error && (
          <div
            role="alert"
            className="flex flex-col gap-3 rounded-sm border border-destructive/60 bg-card p-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">{error.message}</p>
            <Button
              variant="outline"
              size="sm"
              disabled={isFetching}
              aria-busy={isFetching}
              onClick={() => refetch()}
            >
              {isFetching && (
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

        {profile && (
          <>
            <ProfileForm key={profile.id} profile={profile} />

            <section
              aria-labelledby="sessions-heading"
              className="space-y-4 border-t border-border pt-8"
            >
              <div>
                <h2
                  id="sessions-heading"
                  className="text-sm font-medium text-foreground"
                >
                  Active sessions
                </h2>
                <p className="mt-1 text-sm text-muted-foreground">
                  Sign out of this browser or revoke every signed-in device
                </p>
              </div>
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  disabled={sessionBusy}
                  aria-busy={logoutMutation.isPending}
                  onClick={() => logoutMutation.mutate()}
                >
                  {logoutMutation.isPending && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>Sign out</span>
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={sessionBusy}
                  aria-busy={logoutAllMutation.isPending}
                  onClick={() => logoutAllMutation.mutate()}
                  className="border-border text-foreground hover:border-destructive/60 hover:text-destructive"
                >
                  {logoutAllMutation.isPending && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>Sign out all devices</span>
                </Button>
              </div>
              {(logoutMutation.error || logoutAllMutation.error) && (
                <p role="alert" className="text-sm text-destructive">
                  {logoutMutation.error?.message ??
                    logoutAllMutation.error?.message}
                </p>
              )}
            </section>
          </>
        )}
      </main>
    </div>
  );
}
