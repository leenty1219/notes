---
title: "AppSchema.NotesEntity"
path: /documentation/appintents/appschema/notesentity
url: https://developer.apple.com/documentation/appintents/appschema/notesentity
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.NotesEntity

*Protocol*

Identifies entity schemas in the notes domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol NotesEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`account`](notesentity/account.md) — An entity schema for an account.
- [`folder`](notesentity/folder.md) — An entity schema for a folder.
- [`note`](notesentity/note.md) — An entity schema for a note.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`account`](notesentity/account.md) — An entity schema for an account.
- [`folder`](notesentity/folder.md) — An entity schema for a folder.
- [`note`](notesentity/note.md) — An entity schema for a note.
