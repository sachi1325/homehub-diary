import { useState } from "react";

type UnlockProfileProps = {
  profileId: string;
  profileName: string;
  onCancel: () => void;
  onUnlock: (password: string) => Promise<void>;
};

function UnlockProfile({
  profileName,
  onCancel,
  onUnlock,
}: UnlockProfileProps) {
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [isUnlocking, setIsUnlocking] = useState(false);

  async function handleSubmit(event: React.SubmitEvent<HTMLFormElement>) {
    event.preventDefault();

    setError("");
    setIsUnlocking(true);

    try {
      await onUnlock(password);
    } catch (err) {
      setError(String(err));
    } finally {
      setIsUnlocking(false);
    }
  }

  return (
    <div>
      <h2>Unlock {profileName}</h2>

      <form onSubmit={handleSubmit}>
        <label htmlFor="profile-password">
          Password
        </label>

        <input
          id="profile-password"
          type="password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          required
          autoFocus
        />

        <button type="submit" disabled={isUnlocking || !password}>
          {isUnlocking ? "Unlocking..." : "Unlock Profile"}
        </button>

        <button type="button" onClick={onCancel}>
          Cancel
        </button>
      </form>

      {error && <p role="alert">{error}</p>}
    </div>
  );
}

export default UnlockProfile;