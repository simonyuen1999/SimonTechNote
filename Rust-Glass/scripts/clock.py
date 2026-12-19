#!/usr/bin/env python3
"""A small Tkinter clock used as a sample launchable application."""

import tkinter as tk
from datetime import datetime


class ClockApp:
    def __init__(self) -> None:
        self.root = tk.Tk()
        self.root.title("Rust Glass - Python Clock")
        self.root.geometry("420x200")
        self.root.minsize(320, 160)
        self.root.configure(bg="#081426")

        self.time = tk.Label(
            self.root,
            font=("Helvetica", 42, "bold"),
            fg="#ffffff",
            bg="#081426",
        )
        self.time.pack(expand=True, fill="both", pady=(22, 0))

        self.date = tk.Label(
            self.root,
            font=("Helvetica", 14),
            fg="#8fb6ff",
            bg="#081426",
        )
        self.date.pack(expand=True, fill="x", pady=(0, 22))

        self.tick()

    def tick(self) -> None:
        now = datetime.now()
        self.time.configure(text=now.strftime("%H:%M:%S"))
        self.date.configure(text=now.strftime("%A, %B %d, %Y"))
        self.root.after(200, self.tick)


if __name__ == "__main__":
    ClockApp().root.mainloop()
