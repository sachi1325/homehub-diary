import type { DiaryEntry } from "../types/diary";
import EntryList from "./EntryList";

type CalendarProps = {
  currentMonth: Date;
  datesWithEntries: string[];
  selectedDate: string | null;
  todayDate: string;
  onSelectDate: (date: string) => void;
  onPreviousMonth: () => void;
  onNextMonth: () => void;
  onGoToToday: () => void;
  selectedDateEntries: DiaryEntry[];
  onWriteEntry: () => void;
  onEdit: (entry: DiaryEntry) => void;
  onDelete: (id: string) => void;
  onConfirmDelete: () => void;
  deleteConfirmationId: string | null;
  setDeleteConfirmationId: (id: string | null) => void;
};

function formatDate(date: Date) {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");

  return `${year}-${month}-${day}`;
}

function Calendar({
  currentMonth,
  datesWithEntries,
  selectedDate,
  todayDate,
  onSelectDate,
  onPreviousMonth,
  onNextMonth,
  onGoToToday,
  selectedDateEntries,
  onWriteEntry,
  onEdit,
  onDelete,
  onConfirmDelete,
  deleteConfirmationId,
  setDeleteConfirmationId,
}: CalendarProps) {
  const year = currentMonth.getFullYear();
  const month = currentMonth.getMonth();

  const firstDayOfMonth = new Date(year, month, 1).getDay();
  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const calendarDays = Array.from(
    { length: firstDayOfMonth + daysInMonth },
    (_, index) => {
        if (index < firstDayOfMonth) {
        return null;
        }

        return index - firstDayOfMonth + 1;
    }
  );

  return (
    <div>
      <div>
        <h2>
          {currentMonth.toLocaleDateString("en-US", {
            month: "long",
            year: "numeric",
          })}
        </h2>
      </div>
      
      <div>
        <button onClick={onPreviousMonth}>
          Previous Month
        </button>

        <button onClick={onGoToToday}>
          Today
        </button>

        <button onClick={onNextMonth}>
          Next Month
        </button>
      </div>

      <div className="calendar-grid">
          {["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].map(
            (day) => (
              <div key={day} className="calendar-day-name">
                {day}
              </div>
            )
          )}

          {calendarDays.map((day, index) => {
            const dateString = 
              day === null ? ""
                : formatDate(new Date(year, month, day));

            const isToday = dateString === todayDate;

            const hasEntry = datesWithEntries.includes(dateString);

            return (
              <div
                key={index}
                className={`calendar-date ${isToday ? "today" : ""} ${
                  selectedDate === dateString ? "selected" : ""
                }`}
                onClick={() => {
                  if (day !== null) {
                    onSelectDate(dateString);
                  }
                }}
              >
                {day}

                {hasEntry && (
                  <span className="entry-indicator"></span>
                )}
              </div>
            );
          })}
        </div>
        {selectedDate && (
          <div>
            <h2>Diary Entries for {selectedDate}</h2>

            <button onClick={onWriteEntry}>
              Write an Entry for This Date
            </button>

            <EntryList
              entries={selectedDateEntries}
              onEdit={onEdit}
              onDelete={onDelete}
              onConfirmDelete={onConfirmDelete}
              deleteConfirmationId={deleteConfirmationId}
              setDeleteConfirmationId={setDeleteConfirmationId}
            />
          </div>
        )}
    </div>
  );
}

export default Calendar;