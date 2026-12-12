import { mount } from "svelte";
import Ruler from "./Ruler.svelte";
import "../lib/theme.css";

const app = mount(Ruler, {
  target: document.getElementById("app")!,
});

export default app;
