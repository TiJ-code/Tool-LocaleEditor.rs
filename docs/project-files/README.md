# Project Files

## What are project files?

Project files are used to save a complete Locale Editor project in one `.lep` file.

They keep the project settings and the localisation files used by the project together. Project files are XML documents and contain the project file format version, tracked localisation files, and project options.

## What are project files used for?

Project files are used to open a complete localisation project instead of selecting every file manually.

They record:

- the project file format version
- the directory where the localisation files are kept
- the localisation files tracked by the project
- project options such as the project name and file format.

Paths are resolved relative to the `.lep` file. This means that a project can be moved together with its localisation directory without changing every file path.

## Project file versions

Each project file format has its own versioned documentation:

| Version | Introduced in         | Supported until | Documentation                   |
|---------|-----------------------|-----------------|---------------------------------|
| `1`     | Locale Editor `0.4.0` | `-`             | [Project File v1](v1/README.md) |
