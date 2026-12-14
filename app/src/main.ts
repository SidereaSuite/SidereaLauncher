import { createApp } from "vue";
import App from "./App.vue";
import { followSystemTheme } from "./logic/theme";
import "./styles/tokens.css";
import "./styles/base.css";

followSystemTheme();
createApp(App).mount("#app");
