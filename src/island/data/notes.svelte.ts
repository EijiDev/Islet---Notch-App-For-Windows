import { Persisted } from "../../lib/persisted.svelte";
import { uid } from "../../lib/format";

export interface Note {
  id: string;
  text: string;
  updated: number;
}

export const notes = new Persisted<Note[]>("notes", [], 600);

export function addNote(): Note {
  const note = { id: uid(), text: "", updated: Date.now() };
  notes.value.unshift(note);
  return note;
}

export function deleteNote(id: string) {
  notes.value = notes.value.filter((n) => n.id !== id);
}

export function noteTitle(n: Note): string {
  const first = n.text.split("\n").find((l) => l.trim());
  return first?.trim().slice(0, 60) || "Empty note";
}
