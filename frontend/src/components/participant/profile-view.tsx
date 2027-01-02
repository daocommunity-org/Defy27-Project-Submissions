"use client";

import { useState, type FormEvent } from "react";
import { Check, ExternalLink, Loader2 } from "lucide-react";

import { SignOutDialog } from "@/components/auth/sign-out-dialog";
import { PageHeader } from "@/components/layout/page-header";
import { ImageUploadField } from "@/components/projects/image-upload-field";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout, useLogoutAll } from "@/hooks/mutations/use-logout";
import { useUpdateMyProfile } from "@/hooks/mutations/use-update-my-profile";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
import { useMyProfile } from "@/hooks/queries/use-my-profile";
import { nullableTrim, safeExternalUrl } from "@/lib/url";
import type { MyProfileDto } from "@/types/api/users";

function ProfileForm({ profile }: { profile: MyProfileDto }) {
  const staff = profile.role === "ADMIN" || profile.role === "OC";
  const updateMutation = useUpdateMyProfile();
  const uploadImageMutation = useUploadImage();
  const [displayNameOverride, setDisplayNameOverride] = useState<string | null>(
    null,
  );
  const [avatarUrlOverride, setAvatarUrlOverride] = useState<string | null>(
    null,
  );
  const [stagedAvatarFile, setStagedAvatarFile] = useState<File | null>(null);
  const [githubUrlOverride, setGithubUrlOverride] = useState<string | null>(
    null,
  );
  const [linkedinUrlOverride, setLinkedinUrlOverride] = useState<string | null>(
    null,
  );
  const [savedNotice, setSavedNotice] = useState(false);
  const [confirmSave, setConfirmSave] = useState(false);

  const displayName = displayNameOverride ?? profile.displayName;
  const avatarUrl = avatarUrlOverride ?? profile.avatarUrl ?? "";
  const githubUrl = githubUrlOverride ?? profile.githubUrl ?? "";
  const linkedinUrl = linkedinUrlOverride ?? profile.linkedinUrl ?? "";

  const isDirty =
    displayName.trim() !== profile.displayName ||
    stagedAvatarFile !== null ||
    nullableTrim(avatarUrl) !== profile.avatarUrl ||
    nullableTrim(githubUrl) !== profile.githubUrl ||
    nullableTrim(linkedinUrl) !== profile.linkedinUrl;

  const isSaving = updateMutation.isPending || uploadImageMutation.isPending;
  const saveError = uploadImageMutation.error ?? updateMutation.error;

  const fieldError = (path: string) =>
    updateMutation.error?.fields.find((f) => f.path === path)?.message;

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    if (!isDirty || !displayName.trim()) return;
    updateMutation.reset();
    uploadImageMutation.reset();
    setSavedNotice(false);
    setConfirmSave(true);
  };

  const confirmProfileSave = async () => {
    try {
      let nextAvatarUrl = nullableTrim(avatarUrl);
      if (stagedAvatarFile) {
        const uploaded = await uploadImageMutation.mutateAsync(stagedAvatarFile);
        nextAvatarUrl = uploaded.url;
        // Persist uploaded URL locally so a retry after a PATCH error does not re-upload.
        setAvatarUrlOverride(uploaded.url);
        setStagedAvatarFile(null);
      }
      await updateMutation.mutateAsync({
        displayName: displayName.trim(),
        avatarUrl: nextAvatarUrl,
        githubUrl: nullableTrim(githubUrl),
        linkedinUrl: nullableTrim(linkedinUrl),
      });
      setDisplayNameOverride(null);
      setAvatarUrlOverride(null);
      setStagedAvatarFile(null);
      setGithubUrlOverride(null);
      setLinkedinUrlOverride(null);
      setSavedNotice(true);
      setConfirmSave(false);
    } catch {
      // Kept open with inline error message
    }
  };

  return (
    <form onSubmit={handleSubmit} className="pane space-y-6">
      <div className="flex flex-wrap items-baseline justify-between gap-2 border-b border-border pb-4">
        <div>
          <h2 className="text-sm font-medium text-foreground">
            {staff
              ? "Profile details"
              : profile.sponsor
                ? "Contact details"
                : "Builder details"}
          </h2>
          <p className="text-xs text-muted-foreground">
            {staff || profile.sponsor
              ? "Manage your public name and links"
              : "Shown to your teammates and on your submission"}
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
        stagedFile={stagedAvatarFile}
        onFileSelect={(file) => {
          setSavedNotice(false);
          uploadImageMutation.reset();
          setStagedAvatarFile(file);
        }}
        onChange={(url) => {
          setSavedNotice(false);
          setStagedAvatarFile(null);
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

      {saveError && !confirmSave && (
        <p role="alert" className="text-sm text-destructive">
          {saveError.message}
        </p>
      )}

      <div className="flex flex-wrap items-center gap-3 border-t border-border pt-6">
        <Button
          type="submit"
          disabled={!isDirty || isSaving || !displayName.trim()}
          aria-busy={isSaving}
        >
          {isSaving && (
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

      <Dialog
        open={confirmSave}
        onOpenChange={(open) => {
          if (!open && !isSaving) setConfirmSave(false);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Save profile changes?</DialogTitle>
            <DialogDescription>
              {staff
                ? "Your name, photo and links will appear on your profile."
                : "Your updated profile details will be visible to teammates and across your submission."}
            </DialogDescription>
          </DialogHeader>
          {saveError && (
            <p role="alert" className="text-xs text-destructive">
              {saveError.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={isSaving}
              onClick={() => setConfirmSave(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              disabled={isSaving}
              aria-busy={isSaving}
              onClick={() => void confirmProfileSave()}
            >
              {isSaving && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Confirm</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </form>
  );
}

export function ProfileView({ index }: { index?: string }) {
  const {
    data: profile,
    error,
    isPending,
    isFetching,
    refetch,
  } = useMyProfile();
  const logoutMutation = useLogout();
  const logoutAllMutation = useLogoutAll();
  const [confirmSignOut, setConfirmSignOut] = useState(false);
  const [confirmLogoutAll, setConfirmLogoutAll] = useState(false);
  const [failedOrgLogoUrl, setFailedOrgLogoUrl] = useState<string | null>(null);

  const sessionBusy = logoutMutation.isPending || logoutAllMutation.isPending;

  return (
    <div>
      <PageHeader
        index={index}
        title="Profile"
        description="Update your profile details and manage active sessions"
      />

      <main className="w-full px-6 py-8 sm:px-8">
        {isPending && (
          <div
            className="grid gap-10 lg:grid-cols-[minmax(0,1fr)_320px]"
            aria-busy="true"
            aria-label="Loading profile"
          >
            <div className="space-y-6">
              <Skeleton className="h-20 w-full rounded-xl" />
              <Skeleton className="h-10 w-full rounded-xl" />
              <Skeleton className="h-10 w-full rounded-xl" />
            </div>
            <Skeleton className="h-36 w-full rounded-xl" />
          </div>
        )}

        {!isPending && error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">{error.message}</p>
            <Button
              variant="outline"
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
          <div className="grid gap-10 lg:grid-cols-[minmax(0,1fr)_320px] lg:gap-12">
            <ProfileForm key={profile.id} profile={profile} />

            <div className="profile-side space-y-4 lg:border-l lg:border-border lg:pl-10">
              {profile.sponsor &&
                (() => {
                  const safeOrgWebsite = safeExternalUrl(
                    profile.sponsor.websiteUrl,
                  );
                  const safeOrgLogo = safeExternalUrl(profile.sponsor.logoUrl);
                  return (
                    <section
                      aria-labelledby="sponsor-org-heading"
                      className="pane space-y-3 border-b border-border pb-6"
                    >
                      <div className="space-y-1">
                        <h2
                          id="sponsor-org-heading"
                          className="text-sm font-medium text-foreground"
                        >
                          Sponsor organization
                        </h2>
                        <p className="text-xs text-muted-foreground">
                          Managed by event organizers
                        </p>
                      </div>
                      <div className="flex items-center gap-3">
                        {safeOrgLogo && failedOrgLogoUrl !== safeOrgLogo && (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={safeOrgLogo}
                            alt={profile.sponsor.name}
                            referrerPolicy="no-referrer"
                            onError={() => setFailedOrgLogoUrl(safeOrgLogo)}
                            className="size-10 shrink-0 rounded-lg object-cover"
                          />
                        )}
                        <div className="min-w-0">
                          <p className="truncate text-sm font-medium text-foreground">
                            {profile.sponsor.name}
                          </p>
                          {safeOrgWebsite && (
                            <a
                              href={safeOrgWebsite}
                              target="_blank"
                              rel="noopener noreferrer"
                              className="inline-flex items-center gap-1 text-xs text-primary hover:underline"
                            >
                              <span>Website</span>
                              <ExternalLink
                                className="size-3.5"
                                strokeWidth={1.5}
                                aria-hidden="true"
                              />
                            </a>
                          )}
                        </div>
                      </div>
                    </section>
                  );
                })()}

              <section
                aria-labelledby="sessions-heading"
                className="pane space-y-4 border-t border-border pt-8 lg:border-t-0 lg:pt-0"
              >
                <div className="space-y-1 border-b border-border pb-4">
                  <h2
                    id="sessions-heading"
                    className="text-sm font-medium text-foreground"
                  >
                    Active sessions
                  </h2>
                  <p className="text-xs text-muted-foreground">
                    Sign out of this browser or revoke every signed-in device
                  </p>
                </div>
                <div className="flex flex-col gap-2.5">
                  <Button
                    variant="outline"
                    disabled={sessionBusy}
                    aria-busy={logoutMutation.isPending}
                    onClick={() => {
                      logoutMutation.reset();
                      setConfirmSignOut(true);
                    }}
                    className="w-full"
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
                    disabled={sessionBusy}
                    onClick={() => {
                      logoutAllMutation.reset();
                      setConfirmLogoutAll(true);
                    }}
                    className="w-full border-border text-foreground hover:border-destructive/60 hover:text-destructive"
                  >
                    <span>Sign out all devices</span>
                  </Button>
                </div>
                {logoutMutation.error && (
                  <p role="alert" className="text-xs text-destructive">
                    {logoutMutation.error.message}
                  </p>
                )}
              </section>
            </div>
          </div>
        )}
      </main>

      <SignOutDialog
        open={confirmSignOut}
        onOpenChange={setConfirmSignOut}
        isPending={logoutMutation.isPending}
        error={logoutMutation.error?.message}
        onConfirm={() => logoutMutation.mutate()}
      />

      <Dialog
        open={confirmLogoutAll}
        onOpenChange={(open) => {
          if (!open && !logoutAllMutation.isPending) {
            setConfirmLogoutAll(false);
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Sign out all devices?</DialogTitle>
            <DialogDescription>
              This revokes every active session across all browsers and devices,
              including this one. You will need to sign in again.
            </DialogDescription>
          </DialogHeader>
          {logoutAllMutation.error && (
            <p role="alert" className="text-xs text-destructive">
              {logoutAllMutation.error.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={logoutAllMutation.isPending}
              onClick={() => setConfirmLogoutAll(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              disabled={logoutAllMutation.isPending}
              aria-busy={logoutAllMutation.isPending}
              onClick={async () => {
                try {
                  await logoutAllMutation.mutateAsync();
                  setConfirmLogoutAll(false);
                } catch {
                  // Kept open with inline error message
                }
              }}
            >
              {logoutAllMutation.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Confirm</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
