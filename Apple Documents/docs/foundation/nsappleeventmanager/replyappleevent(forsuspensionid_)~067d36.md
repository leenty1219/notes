---
title: "replyAppleEvent(forSuspensionID:)"
path: /documentation/foundation/nsappleeventmanager/replyappleevent(forsuspensionid:)
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/replyappleevent(forsuspensionid:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# replyAppleEvent(forSuspensionID:)

*Instance Method*

Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the corresponding reply event descriptor.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func replyAppleEvent(forSuspensionID suspensionID: NSAppleEventManager.SuspensionID) -> NSAppleEventDescriptor
```

## Discussion

This descriptor, including any mutations, will be returned to the sender of the suspended event when handling of the event is resumed, if the sender has requested a reply. The effects of retaining the descriptor are undefined; it may be copied, but mutations of the copy are returned to the sender of the suspended event. [`replyAppleEvent(forSuspensionID:)`](replyappleevent(forsuspensionid_)~067d36.md) may be invoked in any thread, not just the one in which the corresponding invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) occurred.

## See Also

### Suspending and resuming Apple events

- [`appleEvent(forSuspensionID:)`](appleevent(forsuspensionid_)~7a6fdb.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the descriptor for the event whose handling was suspended.
- [`currentAppleEvent`](currentappleevent.md) — Returns the descriptor for `currentAppleEvent` if an Apple event is being handled on the current thread.
- [`currentReplyAppleEvent`](currentreplyappleevent.md) — Returns the corresponding reply event descriptor if an Apple event is being handled on the current thread.
- [`resume(withSuspensionID:)`](resume(withsuspensionid_)~10048d.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), signal that handling of the suspended event may now continue.
- [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), sets the values that will be returned by subsequent invocations of [`currentAppleEvent`](currentappleevent.md) and...
- [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) — Suspends the handling of the current event and returns an ID that must be used to resume the handling of the event if an Apple event is being handled on the current thread.
- [`NSAppleEventManager.SuspensionID`](suspensionid.md) — Identifies an Apple event whose handling has been suspended. Can be used to resume handling of the Apple event.
