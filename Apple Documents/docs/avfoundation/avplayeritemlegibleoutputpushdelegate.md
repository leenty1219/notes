---
title: "AVPlayerItemLegibleOutputPushDelegate"
path: /documentation/avfoundation/avplayeritemlegibleoutputpushdelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemlegibleoutputpushdelegate
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemLegibleOutputPushDelegate

*Protocol*

Methods you can implement to provide alternative attributed-string output.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemLegibleOutputPushDelegate : AVPlayerItemOutputPushDelegate
```

## Overview

This protocol extends the [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) protocol.

## Topics

### Providing alternative attributed-string output

- [`legibleOutput(_:didOutputAttributedStrings:nativeSampleBuffers:forItemTime:)`](avplayeritemlegibleoutputpushdelegate/legibleoutput(__didoutputattributedstrings_nativesamplebuffers_foritemtime_)~88ea78.md) — Asks the delegate to process the delivery of new textual samples.

## Relationships

### Inherits From

- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the delegate

- [`delegate`](avplayeritemlegibleoutput/delegate.md) — The delegate of the output class.
- [`setDelegate(_:queue:)`](avplayeritemlegibleoutput/setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and a dispatch queue on which the delegate is called.
- [`advanceIntervalForDelegateInvocation`](avplayeritemlegibleoutput/advanceintervalfordelegateinvocation.md) — The time interval, in seconds, that a player item legible output object messages its delegate earlier than normal.
- [`delegateQueue`](avplayeritemlegibleoutput/delegatequeue.md) — The dispatch queue on which the delegate is called.
