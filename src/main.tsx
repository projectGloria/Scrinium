import "@fontsource-variable/inter";
import "@fontsource/jetbrains-mono/400.css";
import "./index.css";

import { createRoot } from "react-dom/client";
import { App } from "./App";
import { NotificationOverlay } from "./features/notifications/NotificationOverlay";
import { appReady } from "./ipc/commands";
import { initTheme } from "./shared/theme";
import { useSession } from "./stores/session";
import { useRepos } from "./stores/repos";

initTheme();

const isNotificationWindow = new URLSearchParams(window.location.search).get("window") === "notification";

if (isNotificationWindow) {
  document.documentElement.dataset.window = "notification";
  createRoot(document.getElementById("root")!).render(<NotificationOverlay />);
} else {
  // The window stays hidden until the first frame is painted with cached data,
  // so the user never sees an empty shell or a spinner.
  await useSession.getState().init();
  if (useSession.getState().status === "signedIn") await useRepos.getState().load();

  createRoot(document.getElementById("root")!).render(<App />);

  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      void appReady().then((ms) => console.info(`[startup] first paint ${ms} ms after process start`));
    }),
  );
}
