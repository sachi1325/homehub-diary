import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type CreateProfileProps = {
  onProfileCreated: () => void;
};

function CreateProfile({ onProfileCreated }: CreateProfileProps) {
  const [name, setName] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [error, setError] = useState("");
  const [recoveryCode, setRecoveryCode] = useState("");
  const [isCreating, setIsCreating] = useState(false);

  async function handleCreateProfile(event: React.SubmitEvent<HTMLFormElement>) {
    event.preventDefault();

    setError("");

    if (!name.trim()) {
      setError("Please enter a profile name.");
      return;
    }

    if (password.length < 12) {
      setError("Password must be at least 12 characters long.");
      return;
    }

    if (password !== confirmPassword) {
      setError("Passwords do not match.");
      return;
    }

    try {
      setIsCreating(true);

      const result = await invoke<{
        profile_id: string;
        recovery_code: string;
      }>("create_profile", {
        name: name.trim(),
        password,
      });

      setRecoveryCode(result.recovery_code);
      setPassword("");
      setConfirmPassword("");
    } catch (err) {
      setError(String(err));
    } finally {
      setIsCreating(false);
    }
  }

  return (
    <div>
      <h2>Create a Profile</h2>

      <form onSubmit={handleCreateProfile}>
        <div>
          <label htmlFor="profile-name">Profile name</label>
          <input
            id="profile-name"
            type="text"
            value={name}
            onChange={(event) => setName(event.target.value)}
            required
          />
        </div>

        <div>
          <label htmlFor="profile-password">Password</label>
          <input
            id="profile-password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            required
          />
        </div>

        <div>
          <label htmlFor="confirm-password">Confirm password</label>
          <input
            id="confirm-password"
            type="password"
            value={confirmPassword}
            onChange={(event) => setConfirmPassword(event.target.value)}
            required
          />
        </div>

        <button type="submit" disabled={isCreating}>
          {isCreating ? "Creating..." : "Create Profile"}
        </button>
      </form>
      {error && <p role="alert">{error}</p>}
      {recoveryCode && (
        <div>
          <h3>Save your recovery code</h3>

          <p>{recoveryCode}</p>

          <p>
            Store this code somewhere safe. It will not be displayed again.
          </p>

          <button
            type="button"
            onClick={onProfileCreated}
          >
            I've saved my recovery code
          </button>
        </div>
      )}
    </div>
  );
}

export default CreateProfile;