---
title: "delegate"
path: /documentation/avfoundation/avplayeritemmetadataoutput/delegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutput/delegate
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# delegate

*Instance Property*

The delegate object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
weak var delegate: (any AVPlayerItemMetadataOutputPushDelegate)? { get }
```

## See Also

### Configuring the delegate

- [`advanceIntervalForDelegateInvocation`](advanceintervalfordelegateinvocation.md) — The time interval, in seconds, the player item metadata output object messages its delegate earlier than normal.
- [`AVPlayerItemMetadataOutputPushDelegate`](../avplayeritemmetadataoutputpushdelegate.md) — Methods you can implement to provide additional metadata.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue on which messages are sent to the delegate.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate is called.
