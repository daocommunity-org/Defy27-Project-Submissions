export type PlatformRole = "ADMIN" | "OC" | "SPONSOR" | "PARTICIPANT";

export interface FieldError {
  path: string;
  code: string;
  message: string;
}

export interface ErrorEnvelope {
  error: {
    code: string;
    message: string;
    fields?: FieldError[];
    requestId?: string;
  };
}

export function roleDashboardPath(role: PlatformRole): string {
  switch (role) {
    case "ADMIN":
      return "/admin";
    case "OC":
      return "/oc";
    case "SPONSOR":
      return "/sponsor";
    case "PARTICIPANT":
      return "/participant";
  }
}

export function roleLabel(role: PlatformRole): string {
  switch (role) {
    case "ADMIN":
      return "Admin";
    case "OC":
      return "Organizer";
    case "SPONSOR":
      return "Sponsor";
    case "PARTICIPANT":
      return "Participant";
  }
}
