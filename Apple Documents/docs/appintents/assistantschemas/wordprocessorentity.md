---
title: "AssistantSchemas.WordProcessorEntity"
path: /documentation/appintents/assistantschemas/wordprocessorentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/wordprocessorentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.WordProcessorEntity

*Protocol*

Assistant schema conformance for app entities that describe text documents.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol WordProcessorEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`document`](wordprocessorentity/document.md) — The app entity describes a text document. *(deprecated)*
- [`page`](wordprocessorentity/page.md) — The app entity describes a page in a text document. *(deprecated)*
- [`template`](wordprocessorentity/template.md) — The app entity describes a text document template. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
