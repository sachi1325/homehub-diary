import { useEffect, useState } from "react";
import type { DiaryEntry } from "../types/diary";
import EntryList from "../components/EntryList";

type AllEntriesProps = {
  savedEntries: DiaryEntry[];
  onEdit: (entry: DiaryEntry) => void;
  onDelete: (id: string) => void;
  onConfirmDelete: () => void;
  deleteConfirmationId: string | null;
  setDeleteConfirmationId: React.Dispatch<
    React.SetStateAction<string | null>
  >;
};

function AllEntries({
  savedEntries,
  onEdit,
  onDelete,
  onConfirmDelete,
  deleteConfirmationId,
  setDeleteConfirmationId,
}: AllEntriesProps) {
  const [currentPage, setCurrentPage] = useState(1);

  const entriesPerPage = 5;

  const sortedEntries = [...savedEntries].sort(
    (a, b) => b.createdAt.localeCompare(a.createdAt)
  );

  const totalPages = Math.ceil(sortedEntries.length / entriesPerPage);

  const startIndex = (currentPage - 1) * entriesPerPage;

  const currentEntries = sortedEntries.slice(
    startIndex,
    startIndex + entriesPerPage
  );

  useEffect(() => {
    const validPage = Math.max(totalPages, 1);

    if (currentPage > validPage) {
      setCurrentPage(validPage);
    }
  }, [currentPage, totalPages]);

  return (
    <section>
      <h1>All Diary Entries</h1>

      <p>
        Showing {sortedEntries.length === 0 ? 0 : startIndex + 1}
        {" - "}
        {Math.min(startIndex + entriesPerPage, sortedEntries.length)}
        {" of "}
        {sortedEntries.length} entries
      </p>

      <EntryList
        entries={currentEntries}
        onEdit={onEdit}
        onDelete={onDelete}
        onConfirmDelete={onConfirmDelete}
        deleteConfirmationId={deleteConfirmationId}
        setDeleteConfirmationId={setDeleteConfirmationId}
      />

      {sortedEntries.length === 0 && (
        <p>No diary entries yet. Start writing your first entry!</p>
      )}

      {totalPages > 1 && (
        <div className="pagination">
          <button
            onClick={() => setCurrentPage(currentPage - 1)}
            disabled={currentPage === 1}
          >
            Previous
          </button>

          <span>
            Page {currentPage} of {totalPages}
          </span>

          <button
            onClick={() => setCurrentPage(currentPage + 1)}
            disabled={currentPage === totalPages}
          >
            Next
          </button>
        </div>
      )}
    </section>
    
  );
}

export default AllEntries;