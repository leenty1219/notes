---
title: "AppSchema.FilesIntent"
path: /documentation/appintents/appschema/filesintent
url: https://developer.apple.com/documentation/appintents/appschema/filesintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.FilesIntent

*Protocol*

Identifies intent schemas in the files domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol FilesIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`createFolder`](filesintent/createfolder.md) — An intent schema that creates a new folder.
- [`deleteFiles`](filesintent/deletefiles.md) — An intent schema that deletes existing files or folders.
- [`moveFiles`](filesintent/movefiles.md) — An intent schema that moves existing files or folders.
- [`openFile`](filesintent/openfile.md) — An intent schema that opens a selected file or folder.
- [`renameFile`](filesintent/renamefile.md) — An intent schema that renames an existing file or folder.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`createFolder`](filesintent/createfolder.md) — An intent schema that creates a new folder.
- [`deleteFiles`](filesintent/deletefiles.md) — An intent schema that deletes existing files or folders.
- [`moveFiles`](filesintent/movefiles.md) — An intent schema that moves existing files or folders.
- [`openFile`](filesintent/openfile.md) — An intent schema that opens a selected file or folder.
- [`renameFile`](filesintent/renamefile.md) — An intent schema that renames an existing file or folder.
