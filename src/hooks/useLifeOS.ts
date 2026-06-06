import { useCallback, useEffect, useMemo, useState } from "react";
import { lifeosService } from "../services/lifeos";
import type { LifeOSData, ResourceKey, Week } from "../types/lifeos";

export function useLifeOS() {
  const [data, setData] = useState<LifeOSData | null>(null);
  const [activeWeekId, setActiveWeekId] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const next = await lifeosService.load();
      setData(next);
      setActiveWeekId((current) => current || next.weeks[0]?.id || "");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const activeWeek = useMemo<Week | undefined>(
    () => data?.weeks.find((week) => week.id === activeWeekId) || data?.weeks[0],
    [activeWeekId, data?.weeks]
  );

  const save = useCallback(
    async <T extends { id?: string }>(key: ResourceKey, input: T) => {
      const record = await lifeosService.save(key, input);
      await refresh();
      return record;
    },
    [refresh]
  );

  const remove = useCallback(
    async (key: ResourceKey, id: string) => {
      await lifeosService.delete(key, id);
      await refresh();
    },
    [refresh]
  );

  const completeTask = useCallback(
    async (id: string) => {
      await lifeosService.completeTask(id);
      await refresh();
    },
    [refresh]
  );

  return {
    data,
    activeWeek,
    activeWeekId,
    setActiveWeekId,
    loading,
    error,
    refresh,
    save,
    remove,
    completeTask,
    createNextWeek: lifeosService.createNextWeek
  };
}
