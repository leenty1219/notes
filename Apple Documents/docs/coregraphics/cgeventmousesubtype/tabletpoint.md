---
title: "CGEventMouseSubtype.tabletPoint"
path: /documentation/coregraphics/cgeventmousesubtype/tabletpoint
url: https://developer.apple.com/documentation/coregraphics/cgeventmousesubtype/tabletpoint
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEventMouseSubtype.tabletPoint

*Case*

Specifies that the mouse event originated from a tablet device, and that the various `kCGTabletEvent` field selectors may be used to obtain tablet-specific data from the mouse event.

**Availability:** Mac Catalyst, macOS

```swift
case tabletPoint
```

## See Also

### Constants

- [`CGEventMouseSubtype.defaultType`](defaulttype.md) — Specifies that the event is an ordinary mouse event, and does not contain additional tablet device information.
- [`CGEventMouseSubtype.tabletProximity`](tabletproximity.md)
