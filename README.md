# Locale Editor Tool

A small native application for working with localisation files.

I want to build this tool in Rust, with Slint for the UI. The idea is to make
localisation work, like with games @QuantumQuestX, feel clear and comfortable.

Open a project, see its locales, and translation keys, and spend less time digging through files by hand.

# My plan

This tool should make it easy to:

- browse translation keys and their values across locales
- spot missing or unfinished translations
- search and filter when a project gets bigger
- edit values without losing track of which key or lanugage you are working on
- save changes back to the project's files

I want to start with the everyday workflow and keep the first version focused.
Import and export support will depend on the formats people need, so the file format
support can grow as the project grosw.

# Why Rust?

Part of this project is that I want to learn more Rust by building something I actually want to use.
I came across Slint on Reddit and it looked like a pretty nice fit for the kind of app I have in mind.

I like that the UI can be described in its own files, instead of building every part directly in Rust, the way
you do with Java Swing. At the same time, it renders the interface as a native app rather than relying
on a browser to draw it, like Tauri or Electron do.

# License

This project is licensed under [Apache-2.0](LICENSE).