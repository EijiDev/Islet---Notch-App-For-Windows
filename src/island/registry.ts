import type { Component } from "svelte";
import type { IconName } from "../lib/Icon.svelte";
import type { TabId } from "./nav.svelte";
import Home from "./widgets/Home.svelte";
import System from "./widgets/System.svelte";
import Clipboard from "./widgets/Clipboard.svelte";
import Notes from "./widgets/Notes.svelte";
import Focus from "./widgets/Focus.svelte";
import Files from "./widgets/Files.svelte";
import Battery from "./widgets/Battery.svelte";
import Weather from "./widgets/Weather.svelte";
import WorldClock from "./widgets/WorldClock.svelte";
import Tools from "./widgets/Tools.svelte";
import Links from "./widgets/Links.svelte";
import Message from "./widgets/Message.svelte";
import Stats from "./widgets/Stats.svelte";
import Lyrics from "./widgets/Lyrics.svelte";

export interface TabDef {
  title: string;
  subtitle: string;
  icon: IconName;
  component: Component;
}

// Single place that defines what a tab is. Header, dock, dock editor and
// panel body all read from here, so adding a widget = one entry + one
// component.
export const TABS: Record<TabId, TabDef> = {
  home: { title: "Home", subtitle: "Everything at a glance", icon: "home", component: Home },
  lyrics: { title: "Lyrics", subtitle: "Synced to the song that's playing", icon: "lyrics", component: Lyrics },
  system: { title: "System", subtitle: "CPU, memory, GPU, disk, network", icon: "cpu", component: System },
  clipboard: { title: "Clipboard", subtitle: "Text and image history", icon: "clipboard", component: Clipboard },
  notes: { title: "Notes", subtitle: "Saved as you type", icon: "note", component: Notes },
  focus: { title: "Timers", subtitle: "Pomodoro, stopwatch, timers", icon: "timer", component: Focus },
  files: { title: "Files", subtitle: "Drop in, drag out", icon: "folder", component: Files },
  battery: { title: "Battery", subtitle: "Health, charge rate, time left", icon: "battery", component: Battery },
  weather: { title: "Weather", subtitle: "Powered by Open-Meteo", icon: "sun", component: Weather },
  clock: { title: "World clock", subtitle: "Time around the world", icon: "globe", component: WorldClock },
  tools: { title: "Ruler", subtitle: "Screen ruler and color picker", icon: "ruler", component: Tools },
  links: { title: "Links", subtitle: "Search and saved links", icon: "link", component: Links },
  message: { title: "Message", subtitle: "Flash a banner from the notch", icon: "message", component: Message },
  stats: { title: "Screen Time", subtitle: "Where your time goes, kept on this PC", icon: "chart", component: Stats },
};
