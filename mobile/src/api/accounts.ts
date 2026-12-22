import { api } from "@/api/client";

export type Account = {
  id: string;
  platform_id: string;
  name: string;
  position: number;
  created_at: string;
};

export async function listAccounts(platformId: string): Promise<Account[]> {
  const { data } = await api.get<Account[]>(
    `/platforms/${platformId}/accounts`,
  );
  return data;
}

export async function createAccount(
  platformId: string,
  name: string,
): Promise<Account> {
  const { data } = await api.post<Account>(
    `/platforms/${platformId}/accounts`,
    { name },
  );
  return data;
}

export async function renameAccount(
  id: string,
  name: string,
): Promise<Account> {
  const { data } = await api.patch<Account>(`/accounts/${id}`, { name });
  return data;
}

export async function deleteAccount(id: string): Promise<void> {
  await api.delete(`/accounts/${id}`);
}
