---
title: "AssistantSchemas.WhiteboardIntent"
path: /documentation/appintents/assistantschemas/whiteboardintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/whiteboardintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.WhiteboardIntent

*Protocol*

Assistant schema conformance for app intents that offer whiteboard functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol WhiteboardIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`createBoard`](whiteboardintent/createboard.md) — The app intent conforms to the schema for creating a new whiteboard canvas. *(deprecated)*
- [`createItem`](whiteboardintent/createitem.md) — The app intent conforms to the schema for creating an item on a whiteboard canvas. *(deprecated)*
- [`deleteBoard`](whiteboardintent/deleteboard.md) — The app intent conforms to the schema for deleting a whiteboard canvas. *(deprecated)*
- [`deleteItem`](whiteboardintent/deleteitem.md) — The app intent conforms to the schema for deleting an item on a whiteboard canvas. *(deprecated)*
- [`openBoard`](whiteboardintent/openboard.md) — The app intent conforms to the schema for opening a new whiteboard canvas. *(deprecated)*
- [`updateBoard`](whiteboardintent/updateboard.md) — The app intent conforms to the schema for updating a whiteboard canvas. *(deprecated)*
- [`updateItem`](whiteboardintent/updateitem.md) — The app intent conforms to the schema for updating an item on a whiteboard canvas. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
