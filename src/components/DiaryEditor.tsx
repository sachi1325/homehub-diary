
import { useEffect, useState } from "react";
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

const predefinedMoods = [
  "Happy",
  "Calm",
  "Excited",
  "Sad",
  "Grateful",
];

function parseMoods(value: string): string[] {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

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
  const [selectedMoods, setSelectedMoods] = useState<string[]>(
    () => parseMoods(mood)
  );
  const [customMood, setCustomMood] = useState("");

  // Keep the selected moods in sync when opening another diary entry.
  useEffect(() => {
    setSelectedMoods(parseMoods(mood));
  }, [mood]);

  function updateMoods(updatedMoods: string[]) {
    setSelectedMoods(updatedMoods);
    setMood(updatedMoods.join(", "));
  }

  function toggleMood(selectedMood: string) {
    const alreadySelected = selectedMoods.some(
      (item) => item.toLowerCase() === selectedMood.toLowerCase()
    );

    if (alreadySelected) {
      updateMoods(
        selectedMoods.filter(
          (item) => item.toLowerCase() !== selectedMood.toLowerCase()
        )
      );
    } else {
      updateMoods([...selectedMoods, selectedMood]);
    }
  }

  function addCustomMood() {
    const newMood = customMood.trim();

    if (!newMood) return;

    const alreadyExists = selectedMoods.some(
      (item) => item.toLowerCase() === newMood.toLowerCase()
    );

    if (!alreadyExists) {
      updateMoods([...selectedMoods, newMood]);
    }

    setCustomMood("");
  }

  const customSelectedMoods = selectedMoods.filter(
    (item) =>
      !predefinedMoods.some(
        (predefined) => predefined.toLowerCase() === item.toLowerCase()
      )
  );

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

      <label>How are you feeling? Select all that apply.</label>

      <div>
        {predefinedMoods.map((item) => (
          <label key={item} style={{ display: "block" }}>
            <input
              type="checkbox"
              checked={selectedMoods.some(
                (selected) => selected.toLowerCase() === item.toLowerCase()
              )}
              onChange={() => toggleMood(item)}
            />
            {item}
          </label>
        ))}
      </div>

      {customSelectedMoods.length > 0 && (
        <div>
          <p>Your custom moods:</p>
          {customSelectedMoods.map((item) => (
            <label key={item} style={{ display: "block" }}>
              <input
                type="checkbox"
                checked
                onChange={() => toggleMood(item)}
              />
              {item}
            </label>
          ))}
        </div>
      )}

      <div>
        <input
          type="text"
          value={customMood}
          onChange={(event) => setCustomMood(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              addCustomMood();
            }
          }}
          placeholder="Add another mood..."
          maxLength={100}
        />

        <button type="button" onClick={addCustomMood}>
          Add Mood
        </button>
      </div>

      <br />

      <small>
        Need help finding the right word?{" "}
        <a
          href="https://www.feelingswheel.com/"
          target="_blank"
          rel="noopener noreferrer"
        >
          Explore the Feelings Wheel
        </a>
      </small>

      <br /><br />

      <label>Your thoughts</label>
      <RichTextEditor content={content} setContent={setContent} />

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