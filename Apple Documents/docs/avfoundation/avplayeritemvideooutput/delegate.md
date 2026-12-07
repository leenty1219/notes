---
title: "delegate"
path: /documentation/avfoundation/avplayeritemvideooutput/delegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/delegate
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

The delegate for the video output object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
weak var delegate: (any AVPlayerItemOutputPullDelegate)? { get }
```

## See Also

### Configuring the delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue for the receiver.
- [`AVPlayerItemOutputPullDelegate`](../avplayeritemoutputpulldelegate.md) — Methods you can implement to respond to pixel buffer changes.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue on which to call delegate methods.
