
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Profile = {
  id: string;
  name: string;
};

type ProfileSelectorProps = {
  refreshKey: number;
  onProfileSelect: (profileId: string, profileName: string) => void;
};

function ProfileSelector({ refreshKey,
    onProfileSelect, }: ProfileSelectorProps) {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    async function loadProfiles() {
      try {
        const result = await invoke<[string, string][]>("list_profiles");
        setProfiles(
          result.map(([id, name]) => ({ id, name }))
        );
      } catch (err) {
        setError(String(err));
      } finally {
        setIsLoading(false);
      }
    }

    loadProfiles();
  }, [refreshKey]);

  if (isLoading) {
    return <p>Loading profiles...</p>;
  }

  if (error) {
    return <p>Could not load profiles: {error}</p>;
  }

  return (
    <div>
      <h2>Your Profiles</h2>

      {profiles.length === 0 ? (
        <p>No profiles found. Create your first profile.</p>
      ) : (
        <ul>
          {profiles.map((profile) => (
            <li key={profile.id}>
              <button
                type="button"
                onClick={() => onProfileSelect(profile.id, profile.name)}
              >
                {profile.name}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export default ProfileSelector;
