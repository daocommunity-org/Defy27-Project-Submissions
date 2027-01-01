export interface TeamMemberDto {
  userId: string;
  email: string;
  displayName: string;
  avatarUrl: string | null;
  githubUrl: string | null;
  linkedinUrl: string | null;
  isLeader: boolean;
  joinedAt: string;
}

export interface TeamDetailDto {
  id: string;
  name: string;
  joinCode?: string;
  leaderId: string;
  memberCount: number;
  minTeamSize: number;
  maxTeamSize: number;
  meetsMinSize: boolean;
  members: TeamMemberDto[];
  createdAt: string;
  updatedAt: string;
}

export interface CreateTeamRequest {
  name: string;
}

export interface JoinTeamRequest {
  joinCode: string;
}

export interface UpdateTeamRequest {
  name?: string;
  rotateJoinCode?: boolean;
  leaderId?: string;
}
