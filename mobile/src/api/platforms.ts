import { api } from "@/api/client";

export type Platform = {
  id: string;
  key: string | null;
  name: string;
  icon: string | null;
  position: number;
  created_at: string;
};

export async function listPlatforms(): Promise<Platform[]> {
  const { data } = await api.get<Platform[]>("/platforms");
  return data;
}

export async function createPlatform(name: string): Promise<Platform> {
  const { data } = await api.post<Platform>("/platforms", { name });
  return data;
}

export async function renamePlatform(
  id: string,
  name: string,
): Promise<Platform> {
  const { data } = await api.patch<Platform>(`/platforms/${id}`, { name });
  return data;
}

export async function deletePlatform(id: string): Promise<void> {
  await api.delete(`/platforms/${id}`);
}
