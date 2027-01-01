import type { PaginationDto } from "./common";

export type TrackKind = "MAIN" | "SPONSOR";

export interface TrackSponsorDto {
  id: string;
  name: string;
  logoUrl: string | null;
  websiteUrl: string | null;
}

export interface TrackPrizeDto {
  id: string;
  trackId: string;
  prizeName: string;
  prize: string;
  description: string | null;
  displayOrder: number;
}

export interface TrackDto {
  id: string;
  name: string;
  kind: TrackKind;
  sponsor?: TrackSponsorDto;
  description: string | null;
  displayOrder: number;
  prizes: TrackPrizeDto[];
  createdAt: string;
  updatedAt: string;
}

export interface ListTracksResponse {
  items: TrackDto[];
  pagination: PaginationDto;
}
