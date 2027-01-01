import type { PlatformRole } from "./common";

export interface SponsorSummaryDto {
  id: string;
  name: string;
  logoUrl: string | null;
  websiteUrl: string | null;
}

export interface MyProfileDto {
  id: string;
  email: string;
  displayName: string;
  avatarUrl: string | null;
  githubUrl: string | null;
  linkedinUrl: string | null;
  role: PlatformRole;
  sponsor?: SponsorSummaryDto | null;
  createdAt: string;
  updatedAt: string;
}

export interface UpdateMyProfileRequest {
  displayName?: string;
  avatarUrl?: string | null;
  githubUrl?: string | null;
  linkedinUrl?: string | null;
}
