---
title: "AssistantSchemas.BooksEntity"
path: /documentation/appintents/assistantschemas/booksentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/booksentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.BooksEntity

*Protocol*

Assistant schema conformance for app entities that describe ebooks or audiobooks.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol BooksEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`audiobook`](booksentity/audiobook.md) — The app entity describes an audiobook. *(deprecated)*
- [`book`](booksentity/book.md) — The app entity describes an ebook. *(deprecated)*
- [`settings`](booksentity/settings.md) — The app entity describes settings for an audiobook or ebook. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
