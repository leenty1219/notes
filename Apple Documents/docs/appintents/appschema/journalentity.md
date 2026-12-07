---
title: "AppSchema.JournalEntity"
path: /documentation/appintents/appschema/journalentity
url: https://developer.apple.com/documentation/appintents/appschema/journalentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.JournalEntity

*Protocol*

Identifies entity schemas in the journal domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol JournalEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`entry`](journalentity/entry.md) — An entity schema for an entry.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`entry`](journalentity/entry.md) — An entity schema for an entry.
