import type { Dispatch, SetStateAction } from "react";
import RichTextEditor from "./RichTextEditor";

type DiaryEditorProps = {
  title: string;
  setTitle: Dispatch<SetStateAction<string>>;

  content: string;
  setContent: Dispatch<SetStateAction<string>>;

  mood: string;
  setMood: Dispatch<SetStateAction<string>>;

  entryDate: string;
  setEntryDate: Dispatch<SetStateAction<string>>;

  editingId: string | null;
  savedMessage: string;

  onSave: () => void;
  onCancelEdit: () => void;
};

function DiaryEditor({
  title,
  setTitle,
  content,
  setContent,
  mood,
  setMood,
  entryDate,
  setEntryDate,
  editingId,
  savedMessage,
  onSave,
  onCancelEdit,
}: DiaryEditorProps) {
  return (
    <div>
      <h2>My Diary Entry</h2>
      <label>Diary Date</label>
      <br />

      <input
        type="date"
        value={entryDate}
        disabled={Boolean(editingId)}
        onChange={(event) => setEntryDate(event.currentTarget.value)}
      />

      <br /><br />

      <label>Entry title</label>
      <br />
      <input
        value={title}
        onChange={(event) => setTitle(event.currentTarget.value)}
        placeholder="Give your entry a title"
      />

      <br /><br />

      <label>How are you feeling?</label>
      <br />
      <select
        value={mood}
        onChange={(event) => setMood(event.currentTarget.value)}
      >
        <option value="Happy">😊 Happy</option>
        <option value="Calm">😌 Calm</option>
        <option value="Excited">🤩 Excited</option>
        <option value="Sad">😔 Sad</option>
        <option value="Grateful">🙏 Grateful</option>
      </select>

      <br /><br />

      <label>Your thoughts</label>
      <RichTextEditor
        content={content}
        setContent={setContent}
      />


      <button onClick={onSave}>
        {editingId ? "Save Changes" : "Save Entry"}
      </button>

      {editingId && (
        <button onClick={onCancelEdit}>
          Cancel Editing
        </button>
      )}

      <p>{savedMessage}</p>

    </div>
  );
}

export default DiaryEditor;