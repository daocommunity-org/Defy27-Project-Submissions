export type EventPhase = "UPCOMING" | "ACTIVE" | "ENDED";

export interface EventSettingsDto {
  name: string;
  timezone: string;
  rulesVersion: string;
  rulesMarkdown: string;
  startAt: string;
  endAt: string;
  showcaseReleaseAt: string;
  minTeamSize: number;
  maxTeamSize: number;
  serverNow: string;
  phase: EventPhase;
  submissionsOpen: boolean;
  showcaseOpen: boolean;
  updatedAt: string;
}
