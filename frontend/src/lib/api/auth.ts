import type { MeResponse } from "@/types/api/auth";
import { apiClient } from "./axios";
import { apiUrl } from "./config";
import { clearCsrfToken } from "./csrf";

export function googleLoginUrl(): string {
  return apiUrl("/api/v1/auth/google/start");
}

export async function getMe(): Promise<MeResponse> {
  const { data } = await apiClient.get<MeResponse>("/api/v1/auth/me");
  return data;
}

export async function logout(): Promise<void> {
  try {
    await apiClient.post("/api/v1/auth/logout");
  } finally {
    clearCsrfToken();
  }
}

export async function logoutAll(): Promise<void> {
  try {
    await apiClient.post("/api/v1/auth/logout-all");
  } finally {
    clearCsrfToken();
  }
}
