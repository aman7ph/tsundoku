import { api } from "@/api/client";

export type SocialLink = {
  id: string;
  category_id: string;
  url: string;
  title: string | null;
  description: string | null;
  shareable: boolean;
  created_at: string;
  updated_at: string;
};

export type NewSocialLink = { url: string; description?: string };

export type SocialLinkChanges = {
  shareable?: boolean;
  title?: string;
  description?: string;
};

export async function listSocialLinks(
  categoryId: string,
): Promise<SocialLink[]> {
  const { data } = await api.get<SocialLink[]>(
    `/social-categories/${categoryId}/links`,
  );
  return data;
}

export async function createSocialLink(
  categoryId: string,
  input: NewSocialLink,
): Promise<SocialLink> {
  const { data } = await api.post<SocialLink>(
    `/social-categories/${categoryId}/links`,
    input,
  );
  return data;
}

export async function updateSocialLink(
  id: string,
  changes: SocialLinkChanges,
): Promise<SocialLink> {
  const { data } = await api.patch<SocialLink>(`/social-links/${id}`, changes);
  return data;
}

export async function deleteSocialLink(id: string): Promise<void> {
  await api.delete(`/social-links/${id}`);
}
