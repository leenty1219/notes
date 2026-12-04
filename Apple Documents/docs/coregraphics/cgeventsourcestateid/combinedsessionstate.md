---
title: "CGEventSourceStateID.combinedSessionState"
path: /documentation/coregraphics/cgeventsourcestateid/combinedsessionstate
url: https://developer.apple.com/documentation/coregraphics/cgeventsourcestateid/combinedsessionstate
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEventSourceStateID.combinedSessionState

*Case*

Specifies that an event source should use the event state table that reflects the combined state of all event sources posting to the current user login session.

**Availability:** Mac Catalyst, macOS

```swift
case combinedSessionState
```

## See Also

### Constants

- [`CGEventSourceStateID.privateState`](privatestate.md) — Specifies that an event source should use a private event state table.
- [`CGEventSourceStateID.hidSystemState`](hidsystemstate.md) — Specifies that an event source should use the event state table that reflects the combined state of all hardware event sources posting from the HID system.
