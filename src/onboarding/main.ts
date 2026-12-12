import { mount } from "svelte";
import Onboarding from "./Onboarding.svelte";
import "../lib/theme.css";

const app = mount(Onboarding, {
  target: document.getElementById("app")!,
});

export default app;
