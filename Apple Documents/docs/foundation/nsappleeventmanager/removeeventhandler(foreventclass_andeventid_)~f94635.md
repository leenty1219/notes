---
title: "removeEventHandler(forEventClass:andEventID:)"
path: /documentation/foundation/nsappleeventmanager/removeeventhandler(foreventclass:andeventid:)
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/removeeventhandler(foreventclass:andeventid:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# removeEventHandler(forEventClass:andEventID:)

*Instance Method*

If an Apple event handler has been registered for the event specified by `eventClass` and `eventID`, removes it.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func removeEventHandler(forEventClass eventClass: AEEventClass, andEventID eventID: AEEventID)
```

## Discussion

Otherwise does nothing.

## See Also

### Working with event handlers

- [`setEventHandler(_:andSelector:forEventClass:andEventID:)`](seteventhandler(__andselector_foreventclass_andeventid_)~9ed83a.md) — Registers the Apple event handler specified by `handler` for the event specified by `eventClass` and `eventID`.
