---
title: "setEventHandler(_:andSelector:forEventClass:andEventID:)"
path: /documentation/foundation/nsappleeventmanager/seteventhandler(_:andselector:foreventclass:andeventid:)
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/seteventhandler(_:andselector:foreventclass:andeventid:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setEventHandler(_:andSelector:forEventClass:andEventID:)

*Instance Method*

Registers the Apple event handler specified by `handler` for the event specified by `eventClass` and `eventID`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setEventHandler(_ handler: Any, andSelector handleEventSelector: Selector, forEventClass eventClass: AEEventClass, andEventID eventID: AEEventID)
```

## Discussion

If an event handler is already registered for the specified event class and event ID, removes it. The signature for `handler` should match the following:

```objc
- (void)handleAppleEvent:(NSAppleEventDescriptor *)event withReplyEvent: (NSAppleEventDescriptor *)replyEvent;
```

## See Also

### Working with event handlers

- [`removeEventHandler(forEventClass:andEventID:)`](removeeventhandler(foreventclass_andeventid_)~f94635.md) — If an Apple event handler has been registered for the event specified by `eventClass` and `eventID`, removes it.
