---
title: "AssistantSchemas.PresentationEntity"
path: /documentation/appintents/assistantschemas/presentationentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/presentationentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.PresentationEntity

*Protocol*

Assistant schema conformance for app entities that describe presentation data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PresentationEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`document`](presentationentity/document.md) — The app entity describes a presentation. *(deprecated)*
- [`slide`](presentationentity/slide.md) — The app entity describes a slide. *(deprecated)*
- [`template`](presentationentity/template.md) — The app entity describes a template for a presentation. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
