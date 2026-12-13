export type Language = "en" | "fr";
export type ProfileKind = "Administrator" | "Standard" | "Child";

export interface Profile {
  id: number;
  name: string;
  avatar: string;
  kind: ProfileKind;
  pinEnabled: boolean;
  createdAt: string;
}
