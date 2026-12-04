---
title: "AppSchema.NotesIntent"
path: /documentation/appintents/appschema/notesintent
url: https://developer.apple.com/documentation/appintents/appschema/notesintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.NotesIntent

*Protocol*

Identifies intent schemas in the notes domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol NotesIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`appendText`](notesintent/appendtext.md) — An intent schema that adds text to the end of an existing note.
- [`createNote`](notesintent/createnote.md) — An intent schema that creates a new note.
- [`updateNote`](notesintent/updatenote.md) — An intent schema that updates a note.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`createNote`](notesintent/createnote.md) — An intent schema that creates a new note.
- [`updateNote`](notesintent/updatenote.md) — An intent schema that updates a note.
- [`appendText`](notesintent/appendtext.md) — An intent schema that adds text to the end of an existing note.
