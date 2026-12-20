# Project File v1

## Version information

| Information                 | Value   |
|-----------------------------|---------|
| Project file version        | `1`     |
| Introduced in Locale Editor | `0.4.0` |
| Supported until             | `-`     |
| File extension              | `.lep`  |

Project File v1 is the first project file format used by Locale Editor. It describes one localisation project and keeps the localisation file directory, tracked files, and project options in one place.

## Example

```xml
<?xml version="1.0" encoding="UTF-8"?>
<project version="1">
    <files directory="translations">
        <file path="display.csv"/>
        <file path="menu.csv"/>
    </files>
    <options>
        <option key="project.name" value="project"/>
        <option key="file.format" value="csv"/>
    </options>
</project>
```

## Structure

### Project element

The `<project>` element is the root element of the file.

The `version` attribute tells Locale Editor which project file format should be used. Project File v1 uses:

```xml
<project version="1">
```

### Files

The `<files>` element contains the localisation files used by the project.

The `directory` attribute is the directory where the files are kept. It is resolved relative to the `.lep` file.

Each `<file>` element contains one tracked file. The `path` attribute is resolved relative to the directory from `<files directory="...">`.

For the example above, a project stored at `projects/game.lep` resolves:

```text
projects/translations/display.csv
projects/translations/menu.csv
```

### Options

The `<options>` element contains project settings.

Each option has a `key` and a `value`:

```xml
<option key="project.name" value="project"/>
```

Project File v1 currently uses these options:

| Key                   | Description                                                          |
|-----------------------|----------------------------------------------------------------------|
| `project.name`        | The name of the localisation project.                                |
| `file.format`         | The format of the tracked localisation files.                        |
| `file.csv.delimiter`  | The CSV format delimiter. Possible values are `comma` & `semicolon`. |
| `file.csv.key-header` | The CSV key header column value.                                     |

Additional options can be added as the project file format grows.

## Options

| Key                   | Description                                                          |
|-----------------------|----------------------------------------------------------------------|
| `project.name`        | The name of the localisation project.                                |
| `file.format`         | The format of the tracked localisation files.                        |
| `file.csv.delimiter`  | The CSV format delimiter. Possible values are `comma` & `semicolon`. |
| `file.csv.key-header` | The CSV key header column value.                                     |

Additional options can be added as the project file format grows.

## Validation

Project File v1 is validated against the embedded `project.xsd` schema when the file is opened.

The schema checks the XML structure and required attributes, including:

- the `<project>` root element and its version
- the `<files>` section and its directory
- tracked file paths
- the `<options>` section
- option keys and values.

Unknown or malformed project files are rejected instead of being opened as incomplete projects.

## Path rules

Paths are relative to the project file location. They should normally use relative paths and should not depend on the current working directory.

The project file does not copy or embed the CSV files. It only records where the files are located and which files belong to the project.