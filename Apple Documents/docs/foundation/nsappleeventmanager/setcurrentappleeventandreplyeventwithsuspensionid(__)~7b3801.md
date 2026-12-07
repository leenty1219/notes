---
title: "setCurrentAppleEventAndReplyEventWithSuspensionID(_:)"
path: /documentation/foundation/nsappleeventmanager/setcurrentappleeventandreplyeventwithsuspensionid(_:)
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager/setcurrentappleeventandreplyeventwithsuspensionid(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setCurrentAppleEventAndReplyEventWithSuspensionID(_:)

*Instance Method*

Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), sets the values that will be returned by subsequent invocations of [`currentAppleEvent`](currentappleevent.md) and [`currentReplyAppleEvent`](currentreplyappleevent.md) to be the event whose handling was suspended and its corresponding reply event, respectively.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setCurrentAppleEventAndReplyEventWithSuspensionID(_ suspensionID: NSAppleEventManager.SuspensionID)
```

## Discussion

Redundant invocations of [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) are ignored.

## See Also

### Suspending and resuming Apple events

- [`appleEvent(forSuspensionID:)`](appleevent(forsuspensionid_)~7a6fdb.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the descriptor for the event whose handling was suspended.
- [`currentAppleEvent`](currentappleevent.md) — Returns the descriptor for `currentAppleEvent` if an Apple event is being handled on the current thread.
- [`currentReplyAppleEvent`](currentreplyappleevent.md) — Returns the corresponding reply event descriptor if an Apple event is being handled on the current thread.
- [`replyAppleEvent(forSuspensionID:)`](replyappleevent(forsuspensionid_)~067d36.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), returns the corresponding reply event descriptor.
- [`resume(withSuspensionID:)`](resume(withsuspensionid_)~10048d.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md), signal that handling of the suspended event may now continue.
- [`suspendCurrentAppleEvent()`](suspendcurrentappleevent().md) — Suspends the handling of the current event and returns an ID that must be used to resume the handling of the event if an Apple event is being handled on the current thread.
- [`NSAppleEventManager.SuspensionID`](suspensionid.md) — Identifies an Apple event whose handling has been suspended. Can be used to resume handling of the Apple event.
