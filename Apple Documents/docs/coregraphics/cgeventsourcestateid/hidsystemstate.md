---
title: "CGEventSourceStateID.hidSystemState"
path: /documentation/coregraphics/cgeventsourcestateid/hidsystemstate
url: https://developer.apple.com/documentation/coregraphics/cgeventsourcestateid/hidsystemstate
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEventSourceStateID.hidSystemState

*Case*

Specifies that an event source should use the event state table that reflects the combined state of all hardware event sources posting from the HID system.

**Availability:** Mac Catalyst, macOS

```swift
case hidSystemState
```

## See Also

### Constants

- [`CGEventSourceStateID.privateState`](privatestate.md) — Specifies that an event source should use a private event state table.
- [`CGEventSourceStateID.combinedSessionState`](combinedsessionstate.md) — Specifies that an event source should use the event state table that reflects the combined state of all event sources posting to the current user login session.
