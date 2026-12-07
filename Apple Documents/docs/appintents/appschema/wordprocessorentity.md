---
title: "AppSchema.WordProcessorEntity"
path: /documentation/appintents/appschema/wordprocessorentity
url: https://developer.apple.com/documentation/appintents/appschema/wordprocessorentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.WordProcessorEntity

*Protocol*

Identifies entity schemas in the word processor domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol WordProcessorEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`document`](wordprocessorentity/document.md) — An entity schema for a document.
- [`page`](wordprocessorentity/page.md) — An entity schema for a page.
- [`template`](wordprocessorentity/template.md) — An entity schema for a template.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`document`](wordprocessorentity/document.md) — An entity schema for a document.
- [`page`](wordprocessorentity/page.md) — An entity schema for a page.
- [`template`](wordprocessorentity/template.md) — An entity schema for a template.
