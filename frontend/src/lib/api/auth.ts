import type { MeResponse } from "@/types/api/auth";
import { apiFetch } from "./client";
import { apiUrl } from "./config";
import { clearCsrfToken } from "./csrf";

export function googleLoginUrl(): string {
  return apiUrl("/api/v1/auth/google/start");
}

export function getMe(): Promise<MeResponse> {
  return apiFetch<MeResponse>("/api/v1/auth/me");
}

export async function logout(): Promise<void> {
  try {
    await apiFetch<void>("/api/v1/auth/logout", { method: "POST" });
  } finally {
    clearCsrfToken();
  }
}

export async function logoutAll(): Promise<void> {
  try {
    await apiFetch<void>("/api/v1/auth/logout-all", { method: "POST" });
  } finally {
    clearCsrfToken();
  }
}
