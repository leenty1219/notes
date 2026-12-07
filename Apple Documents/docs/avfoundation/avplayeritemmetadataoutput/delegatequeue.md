---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemmetadataoutput/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutput/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue on which messages are sent to the delegate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## See Also

### Configuring the delegate

- [`advanceIntervalForDelegateInvocation`](advanceintervalfordelegateinvocation.md) — The time interval, in seconds, the player item metadata output object messages its delegate earlier than normal.
- [`delegate`](delegate.md) — The delegate object.
- [`AVPlayerItemMetadataOutputPushDelegate`](../avplayeritemmetadataoutputpushdelegate.md) — Methods you can implement to provide additional metadata.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate is called.
