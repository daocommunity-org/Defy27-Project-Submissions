import type {
  CreateProjectRequest,
  ProjectDetailDto,
  SubmitProjectRequest,
  UpdateProjectRequest,
} from "@/types/api/projects";
import { apiClient } from "./axios";
import { ApiError } from "./error";

export async function getMyProject(): Promise<ProjectDetailDto | null> {
  try {
    const { data } = await apiClient.get<ProjectDetailDto>(
      "/api/v1/projects/me",
    );
    return data;
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) {
      return null;
    }
    throw err;
  }
}

export async function createProject(
  payload: CreateProjectRequest = {},
): Promise<ProjectDetailDto> {
  const { data } = await apiClient.post<ProjectDetailDto>(
    "/api/v1/projects",
    payload,
  );
  return data;
}

export async function updateMyProject(
  payload: UpdateProjectRequest,
): Promise<ProjectDetailDto> {
  const { data } = await apiClient.patch<ProjectDetailDto>(
    "/api/v1/projects/me",
    payload,
  );
  return data;
}

export async function submitMyProject(
  payload: SubmitProjectRequest,
): Promise<ProjectDetailDto> {
  const { data } = await apiClient.post<ProjectDetailDto>(
    "/api/v1/projects/me/submit",
    payload,
  );
  return data;
}
