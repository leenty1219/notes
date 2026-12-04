---
title: "AssistantSchemas.WhiteboardEntity"
path: /documentation/appintents/assistantschemas/whiteboardentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/whiteboardentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.WhiteboardEntity

*Protocol*

Assistant schema conformance for app entities that describe data for whiteboard functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol WhiteboardEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`board`](whiteboardentity/board.md) — The app entity describes a whiteboard canvas. *(deprecated)*
- [`item`](whiteboardentity/item.md) — The app entity describes an item on a whiteboard canvas. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
