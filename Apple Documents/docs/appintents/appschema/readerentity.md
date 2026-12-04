---
title: "AppSchema.ReaderEntity"
path: /documentation/appintents/appschema/readerentity
url: https://developer.apple.com/documentation/appintents/appschema/readerentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.ReaderEntity

*Protocol*

Identifies entity schemas in the reader domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol ReaderEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`document`](readerentity/document.md) — An entity schema for a document.
- [`page`](readerentity/page.md) — An entity schema for a page.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`document`](readerentity/document.md) — An entity schema for a document.
- [`page`](readerentity/page.md) — An entity schema for a page.
