---
title: "AppSchema.WhiteboardEnum"
path: /documentation/appintents/appschema/whiteboardenum
url: https://developer.apple.com/documentation/appintents/appschema/whiteboardenum
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.WhiteboardEnum

*Protocol*

Identifies enum schemas in the whiteboard domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol WhiteboardEnum : AppSchema.Kind
```

## Topics

### Instance Properties

- [`color`](whiteboardenum/color.md) — An enum schema for a color parameter.
- [`itemType`](whiteboardenum/itemtype.md) — An enum schema for an item type parameter.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Enum`](enum.md)

## See Also

### Types for static parameters

- [`color`](whiteboardenum/color.md) — An enum schema for a color parameter.
- [`itemType`](whiteboardenum/itemtype.md) — An enum schema for an item type parameter.
