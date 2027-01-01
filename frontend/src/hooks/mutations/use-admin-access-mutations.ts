import { useMutation, useQueryClient } from "@tanstack/react-query";

import {
  createAdminAccess,
  disableAdminUser,
  enableAdminUser,
  importAdminAccess,
  restoreAdminAccess,
  revokeAdminAccess,
  updateAdminAccessEmail,
  updateAdminAccessRole,
} from "@/lib/api/admin/access";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  AccessEntryDto,
  AdminUserStatusDto,
  CreateAccessRequest,
  ImportAccessRequest,
  ImportAccessResponse,
  ReasonRequest,
  UpdateAccessEmailRequest,
  UpdateAccessRoleRequest,
} from "@/types/api/admin";

function useInvalidateAccessAndStats() {
  const queryClient = useQueryClient();
  return () => {
    void queryClient.invalidateQueries({
      queryKey: queryKeys.admin.access.all(),
    });
    void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
  };
}

export function useCreateAdminAccess() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<AccessEntryDto, ApiError, CreateAccessRequest>({
    mutationFn: createAdminAccess,
    onSuccess: invalidate,
  });
}

export function useImportAdminAccess() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<ImportAccessResponse, ApiError, ImportAccessRequest>({
    mutationFn: importAdminAccess,
    onSuccess: (res) => {
      if (!res.dryRun) invalidate();
    },
  });
}

export function useUpdateAdminAccessEmail() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AccessEntryDto,
    ApiError,
    { accessId: string; payload: UpdateAccessEmailRequest }
  >({
    mutationFn: ({ accessId, payload }) =>
      updateAdminAccessEmail(accessId, payload),
    onSuccess: invalidate,
  });
}

export function useUpdateAdminAccessRole() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AccessEntryDto,
    ApiError,
    { accessId: string; payload: UpdateAccessRoleRequest }
  >({
    mutationFn: ({ accessId, payload }) =>
      updateAdminAccessRole(accessId, payload),
    onSuccess: invalidate,
  });
}

export function useRevokeAdminAccess() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AccessEntryDto,
    ApiError,
    { accessId: string; payload: ReasonRequest }
  >({
    mutationFn: ({ accessId, payload }) => revokeAdminAccess(accessId, payload),
    onSuccess: invalidate,
  });
}

export function useRestoreAdminAccess() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AccessEntryDto,
    ApiError,
    { accessId: string; payload: ReasonRequest }
  >({
    mutationFn: ({ accessId, payload }) =>
      restoreAdminAccess(accessId, payload),
    onSuccess: invalidate,
  });
}

export function useDisableAdminUser() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AdminUserStatusDto,
    ApiError,
    { userId: string; payload: ReasonRequest }
  >({
    mutationFn: ({ userId, payload }) => disableAdminUser(userId, payload),
    onSuccess: invalidate,
  });
}

export function useEnableAdminUser() {
  const invalidate = useInvalidateAccessAndStats();
  return useMutation<
    AdminUserStatusDto,
    ApiError,
    { userId: string; payload: ReasonRequest }
  >({
    mutationFn: ({ userId, payload }) => enableAdminUser(userId, payload),
    onSuccess: invalidate,
  });
}
