---
title: "delegate"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutput/delegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutput/delegate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# delegate

*Instance Property*

A delegate object for this output.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
weak var delegate: (any AVPlayerItemRenderedLegibleOutputPushDelegate)? { get }
```

## See Also

### Setting a delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate object and the queue on which it’s invoked.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue on which the output calls the delegate object.
- [`AVPlayerItemRenderedLegibleOutputPushDelegate`](../avplayeritemrenderedlegibleoutputpushdelegate.md) — A delegate that handles the rendered pixel buffers produced by a rendered legible output object.
