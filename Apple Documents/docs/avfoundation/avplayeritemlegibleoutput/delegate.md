---
title: "delegate"
path: /documentation/avfoundation/avplayeritemlegibleoutput/delegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemlegibleoutput/delegate
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

The delegate of the output class.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
weak var delegate: (any AVPlayerItemLegibleOutputPushDelegate)? { get }
```

## Discussion

Because the delegate is held using a zeroing-weak reference, this property has a value of `nil` after a delegate that was previously set has been deallocated.

This property does not support key-value observing.

## See Also

### Configuring the delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and a dispatch queue on which the delegate is called.
- [`AVPlayerItemLegibleOutputPushDelegate`](../avplayeritemlegibleoutputpushdelegate.md) — Methods you can implement to provide alternative attributed-string output.
- [`advanceIntervalForDelegateInvocation`](advanceintervalfordelegateinvocation.md) — The time interval, in seconds, that a player item legible output object messages its delegate earlier than normal.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue on which the delegate is called.
