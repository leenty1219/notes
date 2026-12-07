---
title: "AssistantSchemas.FilesIntent"
path: /documentation/appintents/assistantschemas/filesintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/filesintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.FilesIntent

*Protocol*

Assistant schema conformance for app intents that offer file management functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol FilesIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`createFolder`](filesintent/createfolder.md) — The app intent conforms to the schema for creating a folder. *(deprecated)*
- [`deleteFiles`](filesintent/deletefiles.md) — The app intent conforms to the schema for deleting files. *(deprecated)*
- [`moveFiles`](filesintent/movefiles.md) — The app intent conforms to the schema for moving a file. *(deprecated)*
- [`openFile`](filesintent/openfile.md) — The app intent conforms to the schema for opening a file. *(deprecated)*
- [`renameFile`](filesintent/renamefile.md) — The app intent conforms to the schema for renaming a file. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
