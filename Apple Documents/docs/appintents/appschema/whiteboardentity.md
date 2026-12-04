---
title: "AppSchema.WhiteboardEntity"
path: /documentation/appintents/appschema/whiteboardentity
url: https://developer.apple.com/documentation/appintents/appschema/whiteboardentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.WhiteboardEntity

*Protocol*

Identifies entity schemas in the whiteboard domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol WhiteboardEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`board`](whiteboardentity/board.md) — An entity schema for a board.
- [`item`](whiteboardentity/item.md) — An entity schema for an item.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`board`](whiteboardentity/board.md) — An entity schema for a board.
- [`item`](whiteboardentity/item.md) — An entity schema for an item.
