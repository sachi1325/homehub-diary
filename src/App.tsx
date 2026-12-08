import { invoke } from "@tauri-apps/api/core";
import { useState, useEffect } from "react";
import "./App.css";
import {
  saveEntry,
  deleteEntry,
  getDiaryEntries,
  getDiaryEntryCount,
} from "./database/db";import Calendar from "./components/Calendar";
import DiaryEditor from "./components/DiaryEditor";

import Sidebar from "./components/Sidebar";
import Dashboard from "./pages/Dashboard";
import AllEntries from "./pages/AllEntries";
import type { DiaryEntry } from "./types/diary";
import CreateProfile from "./components/profiles/CreateProfile";
import UnlockProfile from "./components/profiles/UnlockProfile";
import Welcome from "./pages/Welcome";
import ProfilesPage from "./pages/ProfilesPage";

function getTodayDate() {
  return formatDate(new Date());
}

function formatDate(date: Date) {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");

  return `${year}-${month}-${day}`;
}

function App() {
  // State variables
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [mood, setMood] = useState("Happy");
  const [savedMessage, setSavedMessage] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [deleteConfirmationId, setDeleteConfirmationId] = useState<string | null>(null);
  const [entryDate, setEntryDate] = useState(getTodayDate);
  const [currentMonth, setCurrentMonth] = useState(new Date());

  const [savedEntries, setSavedEntries] = useState<DiaryEntry[]>([]);
  const [isDatabaseReady, setIsDatabaseReady] = useState(false);
  const [selectedDate, setSelectedDate] = useState<string | null>(
    null
  );
  const [activePage, setActivePage] = useState("Dashboard");
  const [profilesRefreshKey, setProfilesRefreshKey] = useState(0);
  const [selectedProfileId, setSelectedProfileId] = useState<string | null>(null);
  const [selectedProfileName, setSelectedProfileName] = useState("");
  const [isProfileUnlocked, setIsProfileUnlocked] = useState(false);
  const [returnScreen, setReturnScreen] = useState<
    "welcome" | "diary"
  >("welcome");
  const [currentScreen, setCurrentScreen] = useState<
    "welcome" | "create-profile" | "unlock" | "diary"
  >("welcome");

  const today = new Date();
  const todayDateString = formatDate(today);

  const datesWithEntries = savedEntries.map(
    (entry) => entry.entryDate
  );

  const selectedDateEntries = savedEntries.filter(
    (entry) => entry.entryDate === selectedDate
  );

  function handleDelete(id: string) {
    setDeleteConfirmationId(id);
  }

  async function confirmDelete() {
    if (!deleteConfirmationId) {
      return;
    }

    if (!isDatabaseReady || !selectedProfileId) {
      return;
    }

    try {
      await deleteEntry(selectedProfileId, deleteConfirmationId);

      const updatedEntries = savedEntries.filter(
        (entry) => entry.id !== deleteConfirmationId
      );

      setSavedEntries(updatedEntries);
      setSavedMessage("Diary entry deleted successfully!");

      if (editingId === deleteConfirmationId) {
        setEditingId(null);
        setTitle("");
        setContent("");
        setMood("Happy");
      }

      setDeleteConfirmationId(null);
    } catch (error) {
      console.error("Could not delete diary entry:", error);
      setSavedMessage("Could not delete diary entry. Please try again.");
    }
  }

  // Save button handler
  async function handleSave() {
    if (!isDatabaseReady) {
      setSavedMessage("Database is still loading. Please try again.");
      return;
    }
    if (!title.trim() || !content.trim()) {
      setSavedMessage("Please enter a title and your thoughts.");
      return;
    }

    const now = new Date();

    if (editingId) {
      // Update an existing entry
      const updatedEntries = savedEntries.map((entry) => {
        if (entry.id === editingId) {
          return {
            ...entry,
            title: title,
            mood: mood,
            content: content,
            updatedAt: now.toISOString(),
          };
        }

        return entry;
      });

      const updatedEntry = updatedEntries.find(
        (entry) => entry.id === editingId
      );

      if (updatedEntry) {
        await saveEntry(selectedProfileId!, updatedEntry);
      }

      setSavedEntries(updatedEntries);
      setSavedMessage("Your diary entry has been updated!");
    } else {
      // Create a new entry
      const newEntry: DiaryEntry = {
        id: crypto.randomUUID(),
        title: title,
        mood: mood,
        content: content,
        entryDate: entryDate,
        createdAt: now.toISOString(),
        updatedAt: now.toISOString(),
      };

      await saveEntry(selectedProfileId!, newEntry);

      setSavedEntries([...savedEntries, newEntry]);
      setSavedMessage("Your diary entry has been saved!");
    }

    setTitle("");
    setContent("");
    setMood("Happy");
    setEntryDate(getTodayDate());
  }

  function handleEdit(entry: DiaryEntry) {
    setActivePage("New Entry");
    setTitle(entry.title);
    setMood(entry.mood);
    setContent(entry.content);
    setEntryDate(entry.entryDate);

    setEditingId(entry.id);

    setSavedMessage("Editing diary entry...");
  }

  function handleCancelEdit() {
    setEditingId(null);
    setTitle("");
    setContent("");
    setMood("Happy");
    setSavedMessage("Editing cancelled.");
    setEntryDate(getTodayDate());
  }

  function goToPreviousMonth() {
    setSelectedDate(null);
    setCurrentMonth((current) => {
      return new Date(
        current.getFullYear(),
        current.getMonth() - 1,
        1
      );
    });
  }

  function goToNextMonth() {
    setSelectedDate(null);
    setCurrentMonth((current) => {
      return new Date(
        current.getFullYear(),
        current.getMonth() + 1,
        1
      );
    });
  }

  function goToToday() {
    const today = new Date();

    setCurrentMonth(today);
    setSelectedDate(null);
    setEntryDate(getTodayDate());
  }

  function handleWriteEntryForDate() {
    if (!selectedDate) return;
    setActivePage("New Entry");
    setEntryDate(selectedDate);
    setTitle("");
    setContent("");
    setMood("Happy");
    setEditingId(null);
    setSavedMessage("Writing a new entry for " + selectedDate);
  }

  function handlePageChange(page: string) {
    setActivePage(page);

    if (page === "New Entry") {
      setEditingId(null);
      setTitle("");
      setContent("");
      setMood("Happy");
      setEntryDate(getTodayDate());
      setSavedMessage("");
    }
  }

  async function handleUnlock(password: string) {
    if (!selectedProfileId) return;

    setIsDatabaseReady(false);

    try {
      await invoke("unlock_profile", {
        profileId: selectedProfileId,
        password,
      });

      await loadProfileEntries(selectedProfileId);

      setIsDatabaseReady(true);
      setIsProfileUnlocked(true);
      setCurrentScreen("diary");
    } catch (error) {
      setIsDatabaseReady(false);
      throw error;
    }
  }


  async function loadProfileEntries(profileId: string) {
    const totalEntries = await getDiaryEntryCount(profileId);
    const entries: DiaryEntry[] = [];

    for (let offset = 0; offset < totalEntries; offset += 100) {
      const page = await getDiaryEntries(profileId, 100, offset);
      entries.push(...page);
    }

    setSavedEntries(entries);
  }


  const showDatabasePath = async () => {
    try {
      const path = await invoke<string>("get_rust_database_path");
      console.log("HomeHub database path:", path);
    } catch (error) {
      console.error("Could not get database path:", error);
    }
  };

  return (
    <>
      {currentScreen === "welcome" && (
        <Welcome
          refreshKey={profilesRefreshKey}
          onProfileSelect={async (profileId, profileName) => {
            try {
              if (selectedProfileId && isProfileUnlocked) {
                await invoke("lock_profile", {
                  profileId: selectedProfileId,
                });
              }

              setSelectedProfileId(profileId);
              setSelectedProfileName(profileName);
              setIsProfileUnlocked(false);
              setCurrentScreen("unlock");
            } catch (error) {
              console.error("Could not lock previous profile:", error);
            }
          }}
          onCreateProfile={() => {
            setReturnScreen("welcome");
            setCurrentScreen("create-profile");
          }}
        />
      )}

      {currentScreen === "unlock" && selectedProfileId && (
        <UnlockProfile
          profileId={selectedProfileId}
          profileName={selectedProfileName}
          onCancel={() => {
            setSelectedProfileId(null);
            setSelectedProfileName("");
            setCurrentScreen("welcome");
          }}
          onUnlock={handleUnlock}
        />
      )}

      {currentScreen === "create-profile" && (
        <main className="create-profile-screen">
          <button onClick={showDatabasePath}>
            Show Database Path
          </button>
          <CreateProfile
            onProfileCreated={() => {
              setProfilesRefreshKey((current) => current + 1);
              setCurrentScreen(returnScreen);
            }}
          />

          <button
            type="button"
            onClick={() => setCurrentScreen("welcome")}
          >
            Back to Welcome
          </button>
        </main>
      )}

      {currentScreen === "diary" && (
        <div className="app-layout">
          <Sidebar
            activePage={activePage}
            onPageChange={handlePageChange}
          />

          <main className="main-content">
            {activePage === "Profiles" && (
              <ProfilesPage
                refreshKey={profilesRefreshKey}
                currentProfileId={selectedProfileId}
                currentProfileName={selectedProfileName}
                isProfileUnlocked={isProfileUnlocked}
                onProfileSelect={async (profileId, profileName) => {
                  try {
                    if (selectedProfileId && isProfileUnlocked) {
                      await invoke("lock_profile", {
                        profileId: selectedProfileId,
                      });
                    }

                    setSelectedProfileId(profileId);
                    setSelectedProfileName(profileName);
                    setIsProfileUnlocked(false);
                    setCurrentScreen("unlock");
                  } catch (error) {
                    console.error("Could not lock previous profile:", error);
                  }
                }}
                onCreateProfile={() => {
                  setReturnScreen("diary");
                  setCurrentScreen("create-profile");
                }}
                onEntriesImported={async () => {
                  if (selectedProfileId) {
                    await loadProfileEntries(selectedProfileId);
                  }
                }}
              />
            )}

            {selectedProfileId && !isProfileUnlocked && (
              <UnlockProfile
                profileId={selectedProfileId}
                profileName={selectedProfileName}
                onCancel={() => setSelectedProfileId(null)}
                onUnlock={handleUnlock}
              />
            )}

            {isProfileUnlocked && (
              <p>{selectedProfileName} is unlocked!</p>
            )}
            {activePage === "Dashboard" && (
              <Dashboard
                savedEntries={savedEntries}
                onEdit={handleEdit}
                onDelete={handleDelete}
                onConfirmDelete={confirmDelete}
                deleteConfirmationId={deleteConfirmationId}
                setDeleteConfirmationId={setDeleteConfirmationId}
              />
            )}

            {activePage === "Calendar" && (
              <Calendar
                currentMonth={currentMonth}
                datesWithEntries={datesWithEntries}
                selectedDate={selectedDate}
                todayDate={todayDateString}
                onSelectDate={setSelectedDate}
                onPreviousMonth={goToPreviousMonth}
                onNextMonth={goToNextMonth}
                onGoToToday={goToToday}
                selectedDateEntries={selectedDateEntries}
                onWriteEntry={handleWriteEntryForDate}
                onEdit={handleEdit}
                onDelete={handleDelete}
                onConfirmDelete={confirmDelete}
                deleteConfirmationId={deleteConfirmationId}
                setDeleteConfirmationId={setDeleteConfirmationId}
              />
            )}

            {activePage === "New Entry" && (
              <DiaryEditor
                title={title}
                setTitle={setTitle}
                content={content}
                setContent={setContent}
                mood={mood}
                setMood={setMood}
                entryDate={entryDate}
                setEntryDate={setEntryDate}
                editingId={editingId}
                savedMessage={savedMessage}
                onSave={handleSave}
                onCancelEdit={handleCancelEdit}
              />
            )}

            <br /><br />

            {activePage === "All Entries" && (
              <AllEntries
                savedEntries={savedEntries}
                onEdit={handleEdit}
                onDelete={handleDelete}
                onConfirmDelete={confirmDelete}
                deleteConfirmationId={deleteConfirmationId}
                setDeleteConfirmationId={setDeleteConfirmationId}
              />
            )}
          </main>
        </div>
      )}
    </>
  );
}

export default App;
