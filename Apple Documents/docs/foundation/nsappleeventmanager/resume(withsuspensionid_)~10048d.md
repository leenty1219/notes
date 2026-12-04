---
title: "resume(withSuspensionID:)"
path: /documentation/foundation/nsappleeventmanager/resume(withsuspensionid:)
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/resume(withsuspensionid:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# resume(withSuspensionID:)

*Instance Method*

Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), signal that handling of the suspended event may now continue.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func resume(withSuspensionID suspensionID: NSAppleEventManager.SuspensionID)
```

## Discussion

This may result in the immediate sending of the reply event to the sender of the suspended event, if the sender has requested a reply. If `suspensionID` has been used in a previous invocation of [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) the effects of that invocation are completely undone. Redundant invocations of [`resume(withSuspensionID:)`](resume(withsuspensionid_)~10048d.md) are ignored. Subsequent invocations of other `NSAppleEventManager` methods using the same suspension ID are invalid. [`resume(withSuspensionID:)`](resume(withsuspensionid_)~10048d.md) may be invoked in any thread, not just the one in which the corresponding invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) occurred.

## See Also

### Suspending and resuming Apple events

- [`appleEvent(forSuspensionID:)`](appleevent(forsuspensionid_)~7a6fdb.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the descriptor for the event whose handling was suspended.
- [`currentAppleEvent`](currentappleevent.md) — Returns the descriptor for `currentAppleEvent` if an Apple event is being handled on the current thread.
- [`currentReplyAppleEvent`](currentreplyappleevent.md) — Returns the corresponding reply event descriptor if an Apple event is being handled on the current thread.
- [`replyAppleEvent(forSuspensionID:)`](replyappleevent(forsuspensionid_)~067d36.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the corresponding reply event descriptor.
- [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), sets the values that will be returned by subsequent invocations of [`currentAppleEvent`](currentappleevent.md) and...
- [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) — Suspends the handling of the current event and returns an ID that must be used to resume the handling of the event if an Apple event is being handled on the current thread.
- [`NSAppleEventManager.SuspensionID`](suspensionid.md) — Identifies an Apple event whose handling has been suspended. Can be used to resume handling of the Apple event.
