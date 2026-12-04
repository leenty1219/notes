---
title: "AVMetricEvent"
path: /documentation/avfoundation/avmetricevent
url: https://developer.apple.com/documentation/avfoundation/avmetricevent
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVMetricEvent

*Class*

A base class that represents a metric event.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVMetricEvent
```

## Topics

### Inspecting an event

- [`date`](avmetricevent/date.md)
- [`mediaTime`](avmetricevent/mediatime.md)
- [`sessionID`](avmetricevent/sessionid.md)

### Initializers

- [`init(coder:)`](avmetricevent/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMetricContentKeyRequestEvent`](avmetriccontentkeyrequestevent.md) — An event that represents a live streaming content key resource request.
- [`AVMetricDownloadSummaryEvent`](avmetricdownloadsummaryevent.md) — Represents a summary metric event with aggregated metrics for the entire download task.
- [`AVMetricErrorEvent`](avmetricerrorevent.md) — An object that represents a metric event when an error occurs.
- [`AVMetricHLSMediaSegmentRequestEvent`](avmetrichlsmediasegmentrequestevent.md) — An event that represents a live streaming media segment resource request.
- [`AVMetricHLSPlaylistRequestEvent`](avmetrichlsplaylistrequestevent.md) — An event that represents a live streaming playlist resource request.
- [`AVMetricMediaResourceRequestEvent`](avmetricmediaresourcerequestevent.md) — An event that represents a media resource request.
- [`AVMetricPlaybackModeSwitchEvent`](avmetricplaybackmodeswitchevent.md) — Represents a change in playback state, entering one of AVMetricPlaybackMode
- [`AVMetricPlayerItemLikelyToKeepUpEvent`](avmetricplayeritemlikelytokeepupevent.md) — An event that represents when playback is likely to continue without stalling.
- [`AVMetricPlayerItemPlaybackSummaryEvent`](avmetricplayeritemplaybacksummaryevent.md) — An event that represents the combined metrics for the entire playback session.
- [`AVMetricPlayerItemRateChangeEvent`](avmetricplayeritemratechangeevent.md) — An event that represents when the playback rate changes.
- [`AVMetricPlayerItemVariantSwitchEvent`](avmetricplayeritemvariantswitchevent.md) — An event that represents when the player completes a variant switch.
- [`AVMetricPlayerItemVariantSwitchStartEvent`](avmetricplayeritemvariantswitchstartevent.md) — An event that represents when the player attempts a variant switch.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metrics

- [`AVMetrics`](avmetrics.md) — An asynchronous stream of metric information.
- [`AVMergedMetrics`](avmergedmetrics.md) — An asynchronous stream of metric information from different publishers.
- [`AVVideoPerformanceMetrics`](avvideoperformancemetrics.md) — An object that provides metrics related to video playback quality.
- [`AVMetricEventStreamPublisher`](avmetriceventstreampublisher.md) — A type for objects that publish metric events to the event stream.
- [`AVMetricErrorEvent`](avmetricerrorevent.md) — An object that represents a metric event when an error occurs.
- [Metric event types](metric-event-types.md)
