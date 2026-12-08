
import type { DiaryEntry } from "../types/diary";

function getEntryPreview(content: string): string {
  try {
    const parsed = JSON.parse(content);

    if (parsed?.type !== "doc") {
      return content;
    }

    function extractText(node: any): string {
      if (node.type === "text") {
        return node.text ?? "";
      }

      if (node.type === "hardBreak") {
        return "\n";
      }

      const childText = (node.content ?? [])
        .map(extractText)
        .join("");

      if (
        ["paragraph", "heading", "listItem"].includes(node.type)
      ) {
        return childText + " ";
      }

      return childText;
    }

    return extractText(parsed).trim();
  } catch {
    return content;
  }
}

type EntryListProps = {
  entries: DiaryEntry[];
  onEdit: (entry: DiaryEntry) => void;
  onDelete: (id: string) => void;
  onConfirmDelete: () => void;
  deleteConfirmationId: string | null;
  setDeleteConfirmationId: (id: string | null) => void;
};

function EntryList({
  entries,
  onEdit,
  onDelete,
  onConfirmDelete,
  deleteConfirmationId,
  setDeleteConfirmationId,
}: EntryListProps) {
  return (
    <div className="entry-list">
      {entries.map((entry) => (
        <div key={entry.id} className="entry-card">
          <h3>{entry.title || "Untitled Entry"}</h3>

          <p>{entry.entryDate} · {entry.mood}</p>

          <p>
            {getEntryPreview(entry.content).slice(0, 150)}
            {getEntryPreview(entry.content).length > 150 ? "..." : ""}
          </p>

          <button onClick={() => onEdit(entry)}>
            Edit
          </button>

          <button onClick={() => onDelete(entry.id)}>
            Delete
          </button>

          {deleteConfirmationId === entry.id && (
            <div>
              <p>Are you sure you want to delete this entry?</p>

              <button onClick={onConfirmDelete}>
                Yes, Delete
              </button>

              <button onClick={() => setDeleteConfirmationId(null)}>
                Cancel
              </button>
            </div>
          )}
        </div>
      ))}

      {entries.length === 0 && (
        <p>No diary entries to display.</p>
      )}
    </div>
  );
}

export default EntryList;
