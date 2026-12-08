
import { invoke } from "@tauri-apps/api/core";
import type { DiaryEntry } from "../types/diary";

export async function getDiaryEntries(
  profileId: string,
  limit: number,
  offset: number
): Promise<DiaryEntry[]> {
  return invoke("get_diary_entries", {
    profileId,
    limit,
    offset,
  });
}

export async function getDiaryEntryCount(
  profileId: string
): Promise<number> {
  return invoke("get_diary_entry_count", {
    profileId,
  });
}

export async function saveEntry(
  profileId: string,
  entry: DiaryEntry
): Promise<void> {
  return invoke("save_diary_entry", {
    profileId,
    entry,
  });
}

export async function deleteEntry(
  profileId: string,
  id: string
): Promise<void> {
  return invoke("delete_diary_entry", {
    profileId,
    entryId: id,
  });
}
