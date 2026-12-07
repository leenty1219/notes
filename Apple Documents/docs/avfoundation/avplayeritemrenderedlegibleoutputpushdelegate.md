---
title: "AVPlayerItemRenderedLegibleOutputPushDelegate"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutputpushdelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutputpushdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# AVPlayerItemRenderedLegibleOutputPushDelegate

*Protocol*

A delegate that handles the rendered pixel buffers produced by a rendered legible output object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
protocol AVPlayerItemRenderedLegibleOutputPushDelegate : AVPlayerItemOutputPushDelegate
```

## Topics

### Handling rendered pixel buffers

- [`renderedLegibleOutput(_:didOutputRenderedCaptionImages:forItemTime:)`](avplayeritemrenderedlegibleoutputpushdelegate/renderedlegibleoutput(__didoutputrenderedcaptionimages_foritemtime_)~df7250.md) — Tells the delegate that new rendered caption images are available.

## Relationships

### Inherits From

- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting a delegate

- [`delegate`](avplayeritemrenderedlegibleoutput/delegate.md) — A delegate object for this output.
- [`setDelegate(_:queue:)`](avplayeritemrenderedlegibleoutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate object and the queue on which it’s invoked.
- [`delegateQueue`](avplayeritemrenderedlegibleoutput/delegatequeue.md) — The dispatch queue on which the output calls the delegate object.
