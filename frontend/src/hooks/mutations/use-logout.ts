import { useRouter } from "next/navigation";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { logout, logoutAll } from "@/lib/api/auth";
import { ApiError } from "@/lib/api/error";

function useSignOutMutation(mutationFn: () => Promise<void>) {
  const router = useRouter();
  const queryClient = useQueryClient();

  return useMutation<void, ApiError>({
    mutationFn,
    onSuccess: () => {
      queryClient.clear();
      router.replace("/login");
    },
    onError: (err) => {
      if (err.status === 401) {
        queryClient.clear();
        router.replace("/login");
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
