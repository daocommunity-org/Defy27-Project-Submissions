import type {
  EnrichedSponsorApplicationDto,
  ProjectAwardDto,
  ProjectTrackSummaryDto,
} from "./admin";
import type { PaginationDto } from "./common";
import type { DeploymentDto, GalleryImageDto, TechStackDto } from "./projects";

export interface PublicTeamMemberDto {
  userId: string;
  displayName: string;
  avatarUrl: string | null;
  githubUrl: string | null;
  linkedinUrl: string | null;
  isLeader: boolean;
}

export interface SponsorTrackStatsDto {
  trackId: string;
  trackName: string;
  submittedApplicantCount: number;
  ratedCount: number;
  averageFeedbackRating: number | null;
}

export interface SponsorStatsResponse {
  totalSubmittedProjects: number;
  appliedToUsCount: number;
  tracks: SponsorTrackStatsDto[];
}

export interface SponsorProjectSummaryDto {
  id: string;
  slug: string;
  teamId: string;
  teamName: string;
  name: string | null;
  tagline: string | null;
  logoUrl: string | null;
  coverImageUrl: string | null;
  mainTrack: ProjectTrackSummaryDto | null;
  chains: string[];
  techStack: TechStackDto;
  appliedToUs: boolean;
  mySponsorApplications: EnrichedSponsorApplicationDto[];
  awards: ProjectAwardDto[];
  submittedAt: string | null;
  updatedAt: string;
}

export interface ListSponsorProjectsResponse {
  items: SponsorProjectSummaryDto[];
  pagination: PaginationDto;
}

export interface SponsorProjectDetailDto {
  id: string;
  slug: string;
  teamId: string;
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
  appliedToUs: boolean;
  mySponsorApplications: EnrichedSponsorApplicationDto[];
  awards: ProjectAwardDto[];
  submittedAt: string | null;
  createdAt: string;
  updatedAt: string;
}
