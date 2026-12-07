---
title: "AVPlayerItemMetadataOutputPushDelegate"
path: /documentation/avfoundation/avplayeritemmetadataoutputpushdelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutputpushdelegate
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemMetadataOutputPushDelegate

*Protocol*

Methods you can implement to provide additional metadata.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemMetadataOutputPushDelegate : AVPlayerItemOutputPushDelegate
```

## Overview

This protocol extends the [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) protocol.

## Topics

### Combining timed metadata groups

- [`metadataOutput(_:didOutputTimedMetadataGroups:from:)`](avplayeritemmetadataoutputpushdelegate/metadataoutput(__didoutputtimedmetadatagroups_from_)~3413ec.md) — Tells the delegate a new collection of metadata items is available.

## Relationships

### Inherits From

- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the delegate

- [`advanceIntervalForDelegateInvocation`](avplayeritemmetadataoutput/advanceintervalfordelegateinvocation.md) — The time interval, in seconds, the player item metadata output object messages its delegate earlier than normal.
- [`delegate`](avplayeritemmetadataoutput/delegate.md) — The delegate object.
- [`delegateQueue`](avplayeritemmetadataoutput/delegatequeue.md) — The dispatch queue on which messages are sent to the delegate.
- [`setDelegate(_:queue:)`](avplayeritemmetadataoutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate is called.
