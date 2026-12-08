import type { DiaryEntry } from "../types/diary";
import EntryList from "../components/EntryList";

type DashboardProps = {
  savedEntries: DiaryEntry[];
  onEdit: (entry: DiaryEntry) => void;
  onDelete: (id: string) => void;
  onConfirmDelete: () => void;
  deleteConfirmationId: string | null;
  setDeleteConfirmationId: (id: string | null) => void;
};

function Dashboard({
  savedEntries,
  onEdit,
  onDelete,
  onConfirmDelete,
  deleteConfirmationId,
  setDeleteConfirmationId,
}: DashboardProps) {
  const recentEntries = [...savedEntries]
    .sort((a, b) => b.createdAt.localeCompare(a.createdAt))
    .slice(0, 5);

  return (
    <section className="dashboard">
      <h1>Welcome to HomeHub Diary</h1>

      <p>
        Your personal space for memories, thoughts, and everyday moments.
      </p>

      <h2>Your Diary at a Glance</h2>

      <p>Total entries: {savedEntries.length}</p>

      <h2>Recent Entries</h2>

      {recentEntries.length > 0 && <EntryList
        entries={recentEntries}
        onEdit={onEdit}
        onDelete={onDelete}
        onConfirmDelete={onConfirmDelete}
        deleteConfirmationId={deleteConfirmationId}
        setDeleteConfirmationId={setDeleteConfirmationId}
      />}

      {recentEntries.length === 0 && (
        <p>You haven't written any diary entries yet.</p>
      )}
    </section>
  );
}

export default Dashboard;