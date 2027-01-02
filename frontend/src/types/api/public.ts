import type { ProjectAwardDto, ProjectTrackSummaryDto } from "./admin";
import type { PaginationDto, PlatformRole } from "./common";
import type { DeploymentDto, GalleryImageDto, TechStackDto } from "./projects";
import type { PublicTeamMemberDto } from "./sponsor";
import type { TrackPrizeDto, TrackResourceDto } from "./tracks";
import type { SponsorSummaryDto } from "./users";

export interface ShowcaseProjectSummaryDto {
  id: string;
  slug: string;
  teamName: string;
  name: string | null;
  tagline: string | null;
  logoUrl: string | null;
  coverImageUrl: string | null;
  mainTrack: ProjectTrackSummaryDto | null;
  chains: string[];
  techStack: TechStackDto;
  awards: ProjectAwardDto[];
  submittedAt: string | null;
}

export interface ListShowcaseProjectsResponse {
  items: ShowcaseProjectSummaryDto[];
  pagination: PaginationDto;
}

export interface ShowcaseProjectDetailDto {
  id: string;
  slug: string;
  teamName: string;
  members: PublicTeamMemberDto[];
  name: string | null;
  tagline: string | null;
  description: string | null;
  howItsMade: string | null;
  mainTrack: ProjectTrackSummaryDto | null;
  sourceCodeUrl: string | null;
  liveDemoUrl: string | null;
  pitchDeckUrl: string | null;
  logoUrl: string | null;
  coverImageUrl: string | null;
  galleryImages: GalleryImageDto[];
  demoVideoUrl: string | null;
  techStack: TechStackDto;
  chains: string[];
  deployments: DeploymentDto[];
  awards: ProjectAwardDto[];
  submittedAt: string | null;
}

export interface PublicSponsorDto {
  id: string;
  name: string;
  logoUrl: string | null;
  description: string | null;
  websiteUrl: string | null;
  xUrl: string | null;
  linkedinUrl: string | null;
  instagramUrl: string | null;
  githubUrl: string | null;
  discordUrl: string | null;
  telegramUrl: string | null;
}

export interface ListPublicSponsorsResponse {
  items: PublicSponsorDto[];
  pagination: PaginationDto;
}

export interface PublicSponsorTrackDto {
  id: string;
  name: string;
  description: string | null;
  qualificationRequirements: string[];
  extraPoints: string[];
  resources: TrackResourceDto[];
  displayOrder: number;
  prizes: TrackPrizeDto[];
}

export interface PublicSponsorDetailDto extends PublicSponsorDto {
  tracks: PublicSponsorTrackDto[];
}

export interface PublicProfileDto {
  id: string;
  displayName: string;
  avatarUrl: string | null;
  githubUrl: string | null;
  linkedinUrl: string | null;
  role: PlatformRole;
  sponsor?: SponsorSummaryDto | null;
}
