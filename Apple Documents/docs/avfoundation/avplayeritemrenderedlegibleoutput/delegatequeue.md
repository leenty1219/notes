---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutput/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutput/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue on which the output calls the delegate object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## See Also

### Setting a delegate

- [`delegate`](delegate.md) — A delegate object for this output.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate object and the queue on which it’s invoked.
- [`AVPlayerItemRenderedLegibleOutputPushDelegate`](../avplayeritemrenderedlegibleoutputpushdelegate.md) — A delegate that handles the rendered pixel buffers produced by a rendered legible output object.
