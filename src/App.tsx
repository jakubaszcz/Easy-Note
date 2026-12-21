import "./App.css";
import { X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";

export default function App() {
    const appWindow = getCurrentWindow();

    return (
        <main className="flex h-screen w-screen flex-col overflow-hidden bg-[#1e1e1e]">
            <header
                data-tauri-drag-region
                className="flex h-9 shrink-0 select-none items-center justify-between bg-[#181818] pl-4"
            >
                <span
                    data-tauri-drag-region
                    className="text-xs text-neutral-400"
                >
                    Notey
                </span>

                <button
                    onClick={() => appWindow.close()}
                    className="flex h-full w-10 items-center justify-center text-neutral-400 transition-colors hover:bg-red-600 hover:text-white"
                    aria-label="Close window"
                >
                    <X size={16} />
                </button>
            </header>

            <textarea
                className="min-h-0 w-full flex-1 resize-none bg-transparent p-4 text-[#d4d4d4] outline-none placeholder:text-neutral-500"
                placeholder="Write the yap..."
                autoFocus
            />
        </main>
    );
}