import { useEffect, useState } from "react";

/** Returns a ticking epoch-ms timestamp synced from server time, safe under React 19 ESLint rules. */
export function useServerClock(serverNowIso?: string | null): number | null {
  const [tickMs, setTickMs] = useState<number | null>(null);

  useEffect(() => {
    const serverMs = serverNowIso ? Date.parse(serverNowIso) : Number.NaN;
    const offset = Number.isNaN(serverMs) ? 0 : serverMs - Date.now();
    const initial = window.setTimeout(() => {
      setTickMs(Date.now() + offset);
    }, 0);
    const interval = window.setInterval(() => {
      setTickMs(Date.now() + offset);
    }, 1000);
    return () => {
      window.clearTimeout(initial);
      window.clearInterval(interval);
    };
  }, [serverNowIso]);

  return tickMs;
}
