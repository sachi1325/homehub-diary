import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

export async function exportProfileJson(profileId: string) {
  const json = await invoke<string>("export_profile_json", {
    profileId,
  });

  const filePath = await save({
    title: "Export Diary",
    defaultPath: "HomeHub-Diary-Export.json",
    filters: [
      {
        name: "JSON File",
        extensions: ["json"],
      },
    ],
  });

  if (!filePath) return;

  await invoke("write_export_file", {
    filePath,
    contents: json,
  });

  return filePath;
}


export async function importDiaryJson(profileId: string) {
  const filePath = await open({
    title: "Import Diary",
    multiple: false,
    filters: [
      {
        name: "JSON File",
        extensions: ["json"],
      },
    ],
  });

  if (!filePath || Array.isArray(filePath)) return null;

  return invoke<number>("import_diary_json", {
    profileId,
    filePath,
  });
}
