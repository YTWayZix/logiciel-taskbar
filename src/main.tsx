import React from "react";
import ReactDOM from "react-dom/client";
import { ToastProvider } from "./components/ui";
import { Manager } from "./manager/Manager";
import { Popup } from "./popup/Popup";
import "./styles.css";

// Un seul bundle pour les deux fenêtres : la popup est chargée avec `?view=popup`.
const view = new URLSearchParams(location.search).get("view");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {view === "popup" ? (
      <Popup />
    ) : (
      <ToastProvider>
        <Manager />
      </ToastProvider>
    )}
  </React.StrictMode>,
);
