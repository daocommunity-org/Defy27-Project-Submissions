import { useRouter } from "next/navigation";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { logout, logoutAll } from "@/lib/api/auth";
import { ApiError } from "@/lib/api/error";

function useSignOutMutation(mutationFn: () => Promise<void>) {
  const router = useRouter();
  const queryClient = useQueryClient();

  async function clearAndRedirect() {
    await queryClient.cancelQueries();
    queryClient.clear();
    router.replace("/login");
  }

  return useMutation<void, ApiError>({
    mutationFn,
    onSuccess: clearAndRedirect,
    onError: async (err) => {
      if (err.status === 401) {
        await clearAndRedirect();
      }
    },
  });
}

export function useLogout() {
  return useSignOutMutation(logout);
}

export function useLogoutAll() {
  return useSignOutMutation(logoutAll);
}
