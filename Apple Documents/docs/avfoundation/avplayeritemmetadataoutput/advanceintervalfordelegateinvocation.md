---
title: "advanceIntervalForDelegateInvocation"
path: /documentation/avfoundation/avplayeritemmetadataoutput/advanceintervalfordelegateinvocation
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutput/advanceintervalfordelegateinvocation
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# advanceIntervalForDelegateInvocation

*Instance Property*

The time interval, in seconds, the player item metadata output object messages its delegate earlier than normal.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var advanceIntervalForDelegateInvocation: TimeInterval { get set }
```

## Discussion

If  possible, an `AVPlayerItemMetadataOutput` will message its delegate `advanceIntervalForDelegateInvocation` seconds earlier than otherwise. If the value you provide is large, effectively requesting provision of samples earlier than the `AVPlayerItemMetadataOutput` is prepared to act on them, the delegate will be invoked as soon as possible.

## See Also

### Configuring the delegate

- [`delegate`](delegate.md) — The delegate object.
- [`AVPlayerItemMetadataOutputPushDelegate`](../avplayeritemmetadataoutputpushdelegate.md) — Methods you can implement to provide additional metadata.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue on which messages are sent to the delegate.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate is called.
