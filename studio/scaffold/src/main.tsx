import type { ComponentType } from "react";
import { createRoot } from "react-dom/client";
import * as AppMod from "./App.tsx";
import "./globals.css";

const RootApp = (AppMod as { default?: ComponentType; App?: ComponentType }).default ?? (AppMod as { App?: ComponentType }).App;
if (!RootApp) throw new Error("src/App.tsx must export a default or App React component");
createRoot(document.getElementById("root")!).render(<RootApp />);
