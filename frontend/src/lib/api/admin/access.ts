import type {
  AccessEntryDto,
  AccessStatusFilter,
  AdminUserStatusDto,
  CreateAccessRequest,
  ImportAccessRequest,
  ImportAccessResponse,
  ListAccessResponse,
  ReasonRequest,
  UpdateAccessEmailRequest,
  UpdateAccessRoleRequest,
} from "@/types/api/admin";
import type { PlatformRole } from "@/types/api/common";
import { apiClient } from "@/lib/api/axios";

export interface ListAccessParams {
  q?: string;
  role?: PlatformRole;
  status?: AccessStatusFilter;
  registered?: boolean;
  sponsorId?: string;
  page?: number;
  limit?: number;
}

export async function listAdminAccess(
  params: ListAccessParams = {},
): Promise<ListAccessResponse> {
  const { data } = await apiClient.get<ListAccessResponse>(
    "/api/v1/admin/access",
    {
      params: {
        page: params.page ?? 1,
        limit: params.limit ?? 25,
        ...(params.q?.trim() ? { q: params.q.trim() } : {}),
        ...(params.role ? { role: params.role } : {}),
        ...(params.status ? { status: params.status } : {}),
        ...(params.registered !== undefined
          ? { registered: params.registered }
          : {}),
        ...(params.sponsorId ? { sponsorId: params.sponsorId } : {}),
      },
    },
  );
  return data;
}

export async function createAdminAccess(
  payload: CreateAccessRequest,
): Promise<AccessEntryDto> {
  const { data } = await apiClient.post<AccessEntryDto>(
    "/api/v1/admin/access",
    payload,
  );
  return data;
}

export async function importAdminAccess(
  payload: ImportAccessRequest,
): Promise<ImportAccessResponse> {
  const { data } = await apiClient.post<ImportAccessResponse>(
    "/api/v1/admin/access/import",
    payload,
  );
  return data;
}

export async function updateAdminAccessEmail(
  accessId: string,
  payload: UpdateAccessEmailRequest,
): Promise<AccessEntryDto> {
  const { data } = await apiClient.patch<AccessEntryDto>(
    `/api/v1/admin/access/${encodeURIComponent(accessId)}/email`,
    payload,
  );
  return data;
}

export async function updateAdminAccessRole(
  accessId: string,
  payload: UpdateAccessRoleRequest,
): Promise<AccessEntryDto> {
  const { data } = await apiClient.patch<AccessEntryDto>(
    `/api/v1/admin/access/${encodeURIComponent(accessId)}`,
    payload,
  );
  return data;
}

export async function revokeAdminAccess(
  accessId: string,
  payload: ReasonRequest,
): Promise<AccessEntryDto> {
  const { data } = await apiClient.post<AccessEntryDto>(
    `/api/v1/admin/access/${encodeURIComponent(accessId)}/revoke`,
    payload,
  );
  return data;
}

export async function restoreAdminAccess(
  accessId: string,
  payload: ReasonRequest,
): Promise<AccessEntryDto> {
  const { data } = await apiClient.post<AccessEntryDto>(
    `/api/v1/admin/access/${encodeURIComponent(accessId)}/restore`,
    payload,
  );
  return data;
}

export async function disableAdminUser(
  userId: string,
  payload: ReasonRequest,
): Promise<AdminUserStatusDto> {
  const { data } = await apiClient.post<AdminUserStatusDto>(
    `/api/v1/admin/users/${encodeURIComponent(userId)}/disable`,
    payload,
  );
  return data;
}

export async function enableAdminUser(
  userId: string,
  payload: ReasonRequest,
): Promise<AdminUserStatusDto> {
  const { data } = await apiClient.post<AdminUserStatusDto>(
    `/api/v1/admin/users/${encodeURIComponent(userId)}/enable`,
    payload,
  );
  return data;
}
