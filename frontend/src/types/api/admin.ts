import type { PaginationDto, PlatformRole } from "./common";
import type {
  DeploymentDto,
  GalleryImageDto,
  ProjectCompletionDto,
  ProjectStatus,
  TechStackDto,
} from "./projects";
import type { TeamMemberDto } from "./teams";
import type { TrackKind, TrackResourceDto } from "./tracks";

export interface ReasonRequest {
  reason: string;
}

// ── Stats ─────────────────────────────────────────────────────────────────

export interface RoleAllowlistStatsDto {
  active: number;
  revoked: number;
  registered: number;
}

export interface AllowlistStatsDto {
  totalActive: number;
  totalRevoked: number;
  totalRegistered: number;
  participant: RoleAllowlistStatsDto;
  sponsor: RoleAllowlistStatsDto;
  oc?: RoleAllowlistStatsDto;
}

export interface TeamStatsDto {
  totalTeams: number;
  validSizeTeams: number;
  invalidSizeTeams: number;
  totalMembers: number;
  minTeamSize: number;
  maxTeamSize: number;
}

export interface TrackProjectCountDto {
  trackId: string;
  trackName: string;
  trackKind: TrackKind;
  submittedCount: number;
}

export interface ProjectStatsDto {
  draft: number;
  submitted: number;
  disqualified: number;
  totalAwards: number;
  byTrack: TrackProjectCountDto[];
}

export interface AdminStatsResponse {
  allowlist: AllowlistStatsDto;
  teams: TeamStatsDto;
  projects: ProjectStatsDto;
}

// ── Event ─────────────────────────────────────────────────────────────────

export interface UpdateEventSettingsRequest {
  name?: string;
  timezone?: string;
  rulesVersion?: string;
  rulesMarkdown?: string;
  startAt?: string;
  endAt?: string;
  showcaseReleaseAt?: string;
  minTeamSize?: number;
  maxTeamSize?: number;
  submissionsOpen?: boolean;
  showcaseOpen?: boolean;
}

// ── Sponsors ──────────────────────────────────────────────────────────────

export interface SponsorDto {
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
  createdAt: string;
  createdBy: string;
  updatedAt: string;
  updatedBy: string | null;
}

export interface ListSponsorsResponse {
  items: SponsorDto[];
  pagination: PaginationDto;
}

export interface CreateSponsorRequest {
  name: string;
  logoUrl?: string;
  description?: string;
  websiteUrl?: string;
  xUrl?: string;
  linkedinUrl?: string;
  instagramUrl?: string;
  githubUrl?: string;
  discordUrl?: string;
  telegramUrl?: string;
}

export interface UpdateSponsorRequest {
  name?: string;
  logoUrl?: string | null;
  description?: string | null;
  websiteUrl?: string | null;
  xUrl?: string | null;
  linkedinUrl?: string | null;
  instagramUrl?: string | null;
  githubUrl?: string | null;
  discordUrl?: string | null;
  telegramUrl?: string | null;
}

// ── Tracks & Prizes ───────────────────────────────────────────────────────

export interface CreateTrackRequest {
  name: string;
  kind: TrackKind;
  sponsorId?: string;
  description?: string;
  qualificationRequirements?: string[];
  extraPoints?: string[];
  resources?: TrackResourceDto[];
  displayOrder?: number;
}

export interface UpdateTrackRequest {
  name?: string;
  kind?: TrackKind;
  sponsorId?: string | null;
  description?: string | null;
  qualificationRequirements?: string[];
  extraPoints?: string[];
  resources?: TrackResourceDto[];
  displayOrder?: number;
}

export interface CreateTrackPrizeRequest {
  prizeName: string;
  prize: string;
  description?: string;
  displayOrder?: number;
}

export interface UpdateTrackPrizeRequest {
  prizeName?: string;
  prize?: string;
  description?: string | null;
  displayOrder?: number;
}

// ── Access & Users ────────────────────────────────────────────────────────

export type AccessStatusFilter = "ACTIVE" | "REVOKED";

export interface AccessEntryDto {
  id: string;
  email: string;
  role: PlatformRole;
  sponsorId: string | null;
  userId: string | null;
  userDisabledAt?: string | null;
  createdAt: string;
  createdBy: string;
  updatedAt: string;
  updatedBy: string | null;
  revokedAt: string | null;
}

export interface ListAccessResponse {
  items: AccessEntryDto[];
  pagination: PaginationDto;
}

export interface CreateAccessRequest {
  email: string;
  role: PlatformRole;
  sponsorId?: string;
}

export type ImportOutcome =
  | "CREATED"
  | "ALREADY_ACTIVE"
  | "DUPLICATE_INPUT"
  | "INVALID_EMAIL"
  | "REVOKED_EXISTS"
  | "ROLE_CONFLICT";

export interface ImportCounts {
  created: number;
  alreadyActive: number;
  duplicateInput: number;
  invalidEmail: number;
  revokedExists: number;
  roleConflict: number;
}

export interface ImportRowResult {
  email: string;
  outcome: ImportOutcome;
}

export interface ImportAccessRequest {
  emails: string[];
  dryRun?: boolean;
}

export interface ImportAccessResponse {
  dryRun: boolean;
  counts: ImportCounts;
  results: ImportRowResult[];
}

export interface UpdateAccessEmailRequest {
  email: string;
  reason: string;
}

export interface UpdateAccessRoleRequest {
  role: PlatformRole;
  sponsorId?: string;
  reason: string;
}

export interface AdminUserStatusDto {
  id: string;
  email: string;
  displayName: string;
  disabledAt: string | null;
  updatedAt: string;
  updatedBy: string | null;
  revokedSessions: number;
}

// ── Teams ─────────────────────────────────────────────────────────────────

export interface AdminTeamDto {
  id: string;
  name: string;
  joinCode: string;
  leaderId: string;
  memberCount: number;
  minTeamSize: number;
  maxTeamSize: number;
  meetsMinSize: boolean;
  members: TeamMemberDto[];
  createdAt: string;
  createdBy: string;
  updatedAt: string;
  updatedBy: string | null;
}

export interface ListAdminTeamsResponse {
  items: AdminTeamDto[];
  pagination: PaginationDto;
}

export interface AdminTransferLeaderRequest {
  newLeaderId: string;
  reason: string;
}

// ── Projects & Awards ─────────────────────────────────────────────────────

export interface ProjectTrackSummaryDto {
  id: string;
  name: string;
  kind: TrackKind;
  sponsorId: string | null;
  sponsorName: string | null;
}

export interface ProjectAwardDto {
  awardId: string;
  prizeId: string;
  trackId: string;
  trackName: string;
  trackKind: TrackKind;
  sponsorId: string | null;
  sponsorName: string | null;
  prizeName: string;
  prize: string;
  awardedAt: string;
}

export interface EnrichedSponsorApplicationDto {
  id: string;
  trackId: string;
  trackName: string;
  sponsorId: string | null;
  sponsorName: string | null;
  integrationExplanation: string | null;
  codeReferenceUrls: string[];
  feedbackRating: number | null;
  feedbackComment: string | null;
}

export interface AdminProjectSummaryDto {
  id: string;
  slug: string;
  status: ProjectStatus;
  revision: number;
  teamId: string;
  teamName: string;
  memberCount: number;
  name: string | null;
  tagline: string | null;
  logoUrl: string | null;
  mainTrack: ProjectTrackSummaryDto | null;
  chains: string[];
  sponsorApplicationCount: number;
  awards: ProjectAwardDto[];
  disqualifiedAt: string | null;
  disqualificationReason: string | null;
  submittedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ListAdminProjectsResponse {
  items: AdminProjectSummaryDto[];
  pagination: PaginationDto;
}

export interface AdminProjectDetailDto {
  id: string;
  slug: string;
  status: ProjectStatus;
  revision: number;
  teamId: string;
  teamName: string;
  members: TeamMemberDto[];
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
  sponsorApplications: EnrichedSponsorApplicationDto[];
  awards: ProjectAwardDto[];
  completion: ProjectCompletionDto;
  disqualifiedAt: string | null;
  disqualificationReason: string | null;
  submittedAt: string | null;
  createdAt: string;
  createdBy: string;
  updatedAt: string;
  updatedBy: string | null;
}

export interface AwardProjectRequest {
  prizeId: string;
}
