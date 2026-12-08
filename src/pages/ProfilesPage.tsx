
import { useState } from "react";
import ProfileSelector from "../components/profiles/ProfileSelector";
import {
  exportProfileJson,
  importDiaryJson,
} from "../database/export";


type ProfilesPageProps = {
  refreshKey: number;
  currentProfileId: string | null;
  currentProfileName: string;
  isProfileUnlocked: boolean;
  onProfileSelect: (profileId: string, profileName: string) => void;
  onCreateProfile: () => void;
  onEntriesImported: () => Promise<void>;
};

function ProfilesPage({
  refreshKey,
  currentProfileId,
  currentProfileName,
  isProfileUnlocked,
  onProfileSelect,
  onCreateProfile,
  onEntriesImported,
}: ProfilesPageProps) {
  const [exportMessage, setExportMessage] = useState("");

  async function handleExport() {
    if (!currentProfileId || !isProfileUnlocked) return;

    try {
      setExportMessage("Preparing export...");

      const filePath = await exportProfileJson(currentProfileId);

      if (filePath) {
        setExportMessage("Diary exported successfully!");
      } else {
        setExportMessage("Export cancelled.");
      }
    } catch (error) {
      console.error("Export failed:", error);
      setExportMessage("Export failed. Please try again.");
    }
  }


  async function handleImport() {
    if (!currentProfileId || !isProfileUnlocked) return;

    try {
      setExportMessage("Importing diary entries...");

      const importedCount = await importDiaryJson(currentProfileId);

      if (importedCount === null) {
        setExportMessage("Import cancelled.");
        return;
      }

      await onEntriesImported();

      setExportMessage(
        `Successfully imported ${importedCount} diary entries!`
      );
    } catch (error) {
      console.error("Diary import failed:", error);
      setExportMessage("Import failed. Please check the JSON file.");
    }
  }


  return (
    <section className="profiles-page">
      <h2>Profile Management</h2>

      <div className="current-profile">
        <h3>Current Profile</h3>

        {currentProfileId ? (
          <>
            <p>{currentProfileName}</p>
            <p>
              Status: {isProfileUnlocked ? "Unlocked" : "Locked"}
            </p>

            <button
              type="button"
              onClick={handleExport}
              disabled={!isProfileUnlocked}
            >
              Export Diary as JSON
            </button>


            <button
              onClick={handleImport}
              disabled={!isProfileUnlocked}
            >
              Import JSON
            </button>


            {exportMessage && <p>{exportMessage}</p>}
          </>
        ) : (
          <p>No profile selected.</p>
        )}
      </div>

      <div className="available-profiles">
        <ProfileSelector
          refreshKey={refreshKey}
          onProfileSelect={onProfileSelect}
        />
      </div>

      <button type="button" onClick={onCreateProfile}>
        + Create New Profile
      </button>
    </section>
  );
}

export default ProfilesPage;
