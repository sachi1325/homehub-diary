export type DiaryEntry = {
  id: string;
  title: string;
  mood: string;
  content: string;
  entryDate: string;
  createdAt: string;
  updatedAt: string;
  selectedDateEntries: DiaryEntry[];
  onWriteEntry: () => void;
};