import type { PlatformRole } from "./common";

export interface AuthUser {
  id: string;
  email: string;
  displayName: string;
  avatarUrl: string | null;
  githubUrl: string | null;
  linkedinUrl: string | null;
}

export interface MeResponse {
  user: AuthUser;
  role: PlatformRole;
  sponsorId?: string;
}

export interface CsrfResponse {
  csrfToken: string;
}
