---
title: "currentAppleEvent"
path: /documentation/foundation/nsappleeventmanager/currentappleevent
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/currentappleevent
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# currentAppleEvent

*Instance Property*

Returns the descriptor for `currentAppleEvent` if an Apple event is being handled on the current thread.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var currentAppleEvent: NSAppleEventDescriptor? { get }
```

## Discussion

An Apple event is being handled on the current thread if a handler that was registered with [`setEventHandler(_:andSelector:forEventClass:andEventID:)`](seteventhandler(__andselector_foreventclass_andeventid_)~9ed83a.md) is being messaged at this instant or [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) has just been invoked. Returns `nil` otherwise. The effects of mutating or retaining the returned descriptor are undefined, although it may be copied.

## See Also

### Suspending and resuming Apple events

- [`appleEvent(forSuspensionID:)`](appleevent(forsuspensionid_)~7a6fdb.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the descriptor for the event whose handling was suspended.
- [`currentReplyAppleEvent`](currentreplyappleevent.md) — Returns the corresponding reply event descriptor if an Apple event is being handled on the current thread.
- [`replyAppleEvent(forSuspensionID:)`](replyappleevent(forsuspensionid_)~067d36.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the corresponding reply event descriptor.
- [`resume(withSuspensionID:)`](resume(withsuspensionid_)~10048d.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), signal that handling of the suspended event may now continue.
- [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), sets the values that will be returned by subsequent invocations of [`currentAppleEvent`](currentappleevent.md) and...
- [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) — Suspends the handling of the current event and returns an ID that must be used to resume the handling of the event if an Apple event is being handled on the current thread.
- [`NSAppleEventManager.SuspensionID`](suspensionid.md) — Identifies an Apple event whose handling has been suspended. Can be used to resume handling of the Apple event.
