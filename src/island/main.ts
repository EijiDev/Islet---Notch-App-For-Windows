import { mount } from "svelte";
import Island from "./Island.svelte";
import "../lib/theme.css";

const app = mount(Island, {
  target: document.getElementById("app")!,
});

export default app;
