---
title: "AppSchema.PresentationEntity"
path: /documentation/appintents/appschema/presentationentity
url: https://developer.apple.com/documentation/appintents/appschema/presentationentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.PresentationEntity

*Protocol*

Identifies entity schemas in the presentation domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol PresentationEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`document`](presentationentity/document.md) — An entity schema for a document.
- [`slide`](presentationentity/slide.md) — An entity schema for a slide.
- [`template`](presentationentity/template.md) — An entity schema for a template.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`document`](presentationentity/document.md) — An entity schema for a document.
- [`slide`](presentationentity/slide.md) — An entity schema for a slide.
- [`template`](presentationentity/template.md) — An entity schema for a template.
