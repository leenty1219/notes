---
title: "AVPlayerItemOutputPullDelegate"
path: /documentation/avfoundation/avplayeritemoutputpulldelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutputpulldelegate
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemOutputPullDelegate

*Protocol*

Methods you can implement to respond to pixel buffer changes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemOutputPullDelegate : NSObjectProtocol, Sendable
```

## Overview

The methods in this protocol are called by [`AVPlayerItemVideoOutput`](avplayeritemvideooutput.md) objects.

## Topics

### Responding to pixel buffer changes

- [`outputMediaDataWillChange(_:)`](avplayeritemoutputpulldelegate/outputmediadatawillchange(__)~ecd56b.md) — Tells the delegate that new samples are about to arrive.
- [`outputSequenceWasFlushed(_:)`](avplayeritemoutputpulldelegate/outputsequencewasflushed(__)~f52873.md) — Tells the delegate that a new sample sequence is commencing.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the delegate

- [`setDelegate(_:queue:)`](avplayeritemvideooutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue for the receiver.
- [`delegate`](avplayeritemvideooutput/delegate.md) — The delegate for the video output object.
- [`delegateQueue`](avplayeritemvideooutput/delegatequeue.md) — The dispatch queue on which to call delegate methods.
