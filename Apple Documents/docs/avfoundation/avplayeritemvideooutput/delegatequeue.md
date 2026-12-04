---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemvideooutput/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue on which to call delegate methods.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## See Also

### Configuring the delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue for the receiver.
- [`delegate`](delegate.md) — The delegate for the video output object.
- [`AVPlayerItemOutputPullDelegate`](../avplayeritemoutputpulldelegate.md) — Methods you can implement to respond to pixel buffer changes.
