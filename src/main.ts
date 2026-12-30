import { mount } from "svelte";
import App from "./App.svelte";
import "./theme.css";

import { initialize } from "./services/settings.svelte";

const target = document.getElementById("app")!;
void initialize().then(ready => {
  if (ready) mount(App, { target });
}).catch(error => { target.textContent = "无法加载配置 · " + String(error); });
