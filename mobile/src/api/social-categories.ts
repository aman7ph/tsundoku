import { api } from "@/api/client";

export type SocialCategory = {
  id: string;
  account_id: string;
  name: string;
  icon: string | null;
  position: number;
  created_at: string;
};

export async function listSocialCategories(
  accountId: string,
): Promise<SocialCategory[]> {
  const { data } = await api.get<SocialCategory[]>(
    `/accounts/${accountId}/categories`,
  );
  return data;
}

export async function createSocialCategory(
  accountId: string,
  name: string,
): Promise<SocialCategory> {
  const { data } = await api.post<SocialCategory>(
    `/accounts/${accountId}/categories`,
    { name },
  );
  return data;
}

export async function renameSocialCategory(
  id: string,
  name: string,
): Promise<SocialCategory> {
  const { data } = await api.patch<SocialCategory>(`/social-categories/${id}`, {
    name,
  });
  return data;
}

/** Deletes the category with its links */
export async function deleteSocialCategory(id: string): Promise<void> {
  await api.delete(`/social-categories/${id}`);
}
