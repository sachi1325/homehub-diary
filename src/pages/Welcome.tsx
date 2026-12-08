import ProfileSelector from "../components/profiles/ProfileSelector";

type WelcomeProps = {
  refreshKey: number;
  onProfileSelect: (profileId: string, profileName: string) => void;
  onCreateProfile: () => void;
};

function Welcome({
  refreshKey,
  onProfileSelect,
  onCreateProfile,
}: WelcomeProps) {
  return (
    <main className="welcome-screen">
      <header className="welcome-header">
        <h1>HomeHub Diary</h1>
        <p>Your personal space, your memories.</p>
      </header>

      <section className="welcome-profiles">
        <h2>Choose your profile</h2>

        <ProfileSelector
          refreshKey={refreshKey}
          onProfileSelect={onProfileSelect}
        />

        <button
          type="button"
          onClick={onCreateProfile}
        >
          + Create New Profile
        </button>
      </section>
    </main>
  );
}

export default Welcome;