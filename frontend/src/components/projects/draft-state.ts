import { nullableTrim } from "@/lib/url";
import type {
  DeploymentDto,
  GalleryImageDto,
  ProjectDetailDto,
  SponsorApplicationInput,
  TechStackDto,
  UpdateProjectRequest,
} from "@/types/api/projects";

export interface DraftSponsorApp {
  trackId: string;
  integrationExplanation: string;
  codeReferenceUrls: string[];
  feedbackRating: number | null;
  feedbackComment: string;
}

export interface ProjectDraftState {
  name: string;
  tagline: string;
  description: string;
  howItsMade: string;
  mainTrackId: string;
  sourceCodeUrl: string;
  liveDemoUrl: string;
  pitchDeckUrl: string;
  logoUrl: string;
  coverImageUrl: string;
  galleryImages: GalleryImageDto[];
  demoVideoUrl: string;
  techStack: TechStackDto;
  chains: string[];
  deployments: DeploymentDto[];
  sponsorApplications: DraftSponsorApp[];
}

export function projectToDraft(project: ProjectDetailDto): ProjectDraftState {
  return {
    name: project.name ?? "",
    tagline: project.tagline ?? "",
    description: project.description ?? "",
    howItsMade: project.howItsMade ?? "",
    mainTrackId: project.mainTrackId ?? "",
    sourceCodeUrl: project.sourceCodeUrl ?? "",
    liveDemoUrl: project.liveDemoUrl ?? "",
    pitchDeckUrl: project.pitchDeckUrl ?? "",
    logoUrl: project.logoUrl ?? "",
    coverImageUrl: project.coverImageUrl ?? "",
    galleryImages: project.galleryImages.map((img) => ({
      url: img.url,
      caption: img.caption ?? "",
    })),
    demoVideoUrl: project.demoVideoUrl ?? "",
    techStack: {
      languages: [...project.techStack.languages],
      frameworks: [...project.techStack.frameworks],
      web3Tech: [...project.techStack.web3Tech],
      aiAndMl: [...project.techStack.aiAndMl],
      databasesAndInfra: [...project.techStack.databasesAndInfra],
      otherTools: [...project.techStack.otherTools],
    },
    chains: [...project.chains],
    deployments: project.deployments.map((d) => ({
      contractName: d.contractName,
      contractAddress: d.contractAddress,
      chain: d.chain,
      network: d.network,
      explorerUrl: d.explorerUrl ?? "",
    })),
    sponsorApplications: project.sponsorApplications.map((app) => ({
      trackId: app.trackId,
      integrationExplanation: app.integrationExplanation ?? "",
      codeReferenceUrls: [...app.codeReferenceUrls],
      feedbackRating: app.feedbackRating,
      feedbackComment: app.feedbackComment ?? "",
    })),
  };
}

export interface DraftPayloadWithIndexMaps {
  payload: UpdateProjectRequest;
  /** Maps backend `galleryImages[serverIdx]` back to original `draft.galleryImages[draftIdx]`. */
  galleryIndexMap: number[];
  /** Maps backend `deployments[serverIdx]` back to original `draft.deployments[draftIdx]`. */
  deploymentIndexMap: number[];
}

export function draftToUpdatePayloadWithMaps(
  draft: ProjectDraftState,
  expectedRevision: number,
): DraftPayloadWithIndexMaps {
  const galleryIndexMap: number[] = [];
  const galleryImages: GalleryImageDto[] = [];
  draft.galleryImages.forEach((img, idx) => {
    if (img.url.trim().length > 0 || (img.caption ?? "").trim().length > 0) {
      galleryIndexMap.push(idx);
      galleryImages.push({
        url: img.url.trim(),
        caption: nullableTrim(img.caption ?? ""),
      });
    }
  });

  const deploymentIndexMap: number[] = [];
  const deployments: DeploymentDto[] = [];
  draft.deployments.forEach((d, idx) => {
    if (
      d.contractName.trim().length > 0 ||
      d.contractAddress.trim().length > 0 ||
      d.chain.trim().length > 0 ||
      (d.explorerUrl ?? "").trim().length > 0
    ) {
      deploymentIndexMap.push(idx);
      deployments.push({
        contractName: d.contractName.trim(),
        contractAddress: d.contractAddress.trim(),
        chain: d.chain.trim(),
        network: d.network,
        explorerUrl: nullableTrim(d.explorerUrl ?? ""),
      });
    }
  });

  const sponsorApplications: SponsorApplicationInput[] =
    draft.sponsorApplications.map((app) => ({
      trackId: app.trackId,
      integrationExplanation: nullableTrim(app.integrationExplanation),
      codeReferenceUrls: app.codeReferenceUrls
        .map((url) => url.trim())
        .filter(Boolean),
      feedbackRating: app.feedbackRating,
      feedbackComment: nullableTrim(app.feedbackComment),
    }));

  return {
    payload: {
      expectedRevision,
      name: nullableTrim(draft.name),
      tagline: nullableTrim(draft.tagline),
      description: nullableTrim(draft.description),
      howItsMade: nullableTrim(draft.howItsMade),
      mainTrackId: nullableTrim(draft.mainTrackId),
      sourceCodeUrl: nullableTrim(draft.sourceCodeUrl),
      liveDemoUrl: nullableTrim(draft.liveDemoUrl),
      pitchDeckUrl: nullableTrim(draft.pitchDeckUrl),
      logoUrl: nullableTrim(draft.logoUrl),
      coverImageUrl: nullableTrim(draft.coverImageUrl),
      galleryImages,
      demoVideoUrl: nullableTrim(draft.demoVideoUrl),
      techStack: draft.techStack,
      chains: draft.chains,
      deployments,
      sponsorApplications,
    },
    galleryIndexMap,
    deploymentIndexMap,
  };
}

export function draftToUpdatePayload(
  draft: ProjectDraftState,
  expectedRevision: number,
): UpdateProjectRequest {
  return draftToUpdatePayloadWithMaps(draft, expectedRevision).payload;
}
