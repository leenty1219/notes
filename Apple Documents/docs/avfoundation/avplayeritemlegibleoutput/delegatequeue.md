---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemlegibleoutput/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemlegibleoutput/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue on which the delegate is called.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## Discussion

This property does not support key-value observing.

## See Also

### Configuring the delegate

- [`delegate`](delegate.md) — The delegate of the output class.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and a dispatch queue on which the delegate is called.
- [`AVPlayerItemLegibleOutputPushDelegate`](../avplayeritemlegibleoutputpushdelegate.md) — Methods you can implement to provide alternative attributed-string output.
- [`advanceIntervalForDelegateInvocation`](advanceintervalfordelegateinvocation.md) — The time interval, in seconds, that a player item legible output object messages its delegate earlier than normal.
