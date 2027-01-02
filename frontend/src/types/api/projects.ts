export type ProjectStatus = "DRAFT" | "SUBMITTED" | "DISQUALIFIED";

export type DeploymentNetwork = "MAINNET" | "TESTNET" | "LOCALNET";

export interface GalleryImageDto {
  url: string;
  caption?: string | null;
}

export interface TechStackDto {
  languages: string[];
  frameworks: string[];
  web3Tech: string[];
  aiAndMl: string[];
  databasesAndInfra: string[];
  otherTools: string[];
}

export interface DeploymentDto {
  contractName: string;
  contractAddress: string;
  chain: string;
  network: DeploymentNetwork;
  explorerUrl?: string | null;
}

export interface SponsorApplicationDto {
  id: string;
  trackId: string;
  integrationExplanation: string | null;
  codeReferenceUrls: string[];
  feedbackRating: number | null;
  feedbackComment: string | null;
}

export interface SponsorApplicationInput {
  trackId: string;
  integrationExplanation?: string | null;
  codeReferenceUrls?: string[];
  feedbackRating?: number | null;
  feedbackComment?: string | null;
}

export interface ProjectCompletionDto {
  readyToSubmit: boolean;
  missingFields: string[];
}

export interface SubmittedProjectSnapshotDto {
  submittedRevision: number;
  name: string | null;
  slug: string;
  tagline: string | null;
  description: string | null;
  howItsMade: string | null;
  mainTrackId: string | null;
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
  sponsorApplications: SponsorApplicationDto[];
}

export interface ProjectDetailDto {
  id: string;
  teamId: string;
  slug: string;
  status: ProjectStatus;
  revision: number;
  name: string | null;
  tagline: string | null;
  description: string | null;
  howItsMade: string | null;
  mainTrackId: string | null;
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
  sponsorApplications: SponsorApplicationDto[];
  completion: ProjectCompletionDto;
  submittedRevision: number | null;
  hasUnpublishedChanges: boolean;
  submittedSnapshot?: SubmittedProjectSnapshotDto | null;
  submittedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface CreateProjectRequest {
  name?: string;
}

export interface UpdateProjectRequest {
  expectedRevision: number;
  name?: string | null;
  tagline?: string | null;
  description?: string | null;
  howItsMade?: string | null;
  mainTrackId?: string | null;
  sourceCodeUrl?: string | null;
  liveDemoUrl?: string | null;
  pitchDeckUrl?: string | null;
  logoUrl?: string | null;
  coverImageUrl?: string | null;
  galleryImages?: GalleryImageDto[];
  demoVideoUrl?: string | null;
  techStack?: TechStackDto;
  chains?: string[];
  deployments?: DeploymentDto[];
  sponsorApplications?: SponsorApplicationInput[];
}

export interface SubmitProjectRequest {
  expectedRevision: number;
}
