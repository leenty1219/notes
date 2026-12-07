---
title: "AssistantSchemas.PhotosEntity"
path: /documentation/appintents/assistantschemas/photosentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/photosentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.PhotosEntity

*Protocol*

Assistant schema conformance for app entities that describe media assets.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PhotosEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`album`](photosentity/album.md) — The app entity describes an album. *(deprecated)*
- [`asset`](photosentity/asset.md) *(deprecated)*
- [`recognizedPerson`](photosentity/recognizedperson.md) — The app entity describes a person who appears in an asset. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
