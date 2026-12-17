import { api } from "@/api/client";

export type Resource = {
  id: string;
  category_id: string;
  url: string;
  title: string | null;
  description: string | null;
  visited: boolean;
  shareable: boolean;
  image_url: string | null;
  icon_url: string | null;
  created_at: string;
  updated_at: string;
};

export type NewResource = { url: string; description?: string };

export type ResourceChanges = {
  visited?: boolean;
  shareable?: boolean;
  title?: string;
  description?: string;
};

export async function listResources(categoryId: string): Promise<Resource[]> {
  const { data } = await api.get<Resource[]>(
    `/categories/${categoryId}/resources`,
  );
  return data;
}

export async function updateResource(
  id: string,
  changes: ResourceChanges,
): Promise<Resource> {
  const { data } = await api.patch<Resource>(`/resources/${id}`, changes);
  return data;
}

export async function createResource(
  categoryId: string,
  input: NewResource,
): Promise<Resource> {
  const { data } = await api.post<Resource>(
    `/categories/${categoryId}/resources`,
    input,
  );
  return data;
}
export async function deleteResource(id: string): Promise<void> {
  await api.delete(`/resources/${id}`);
}
