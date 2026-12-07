---
title: "AVVideoPerformanceMetrics"
path: /documentation/avfoundation/avvideoperformancemetrics
url: https://developer.apple.com/documentation/avfoundation/avvideoperformancemetrics
kind: class
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+"
---

# AVVideoPerformanceMetrics

*Class*

An object that provides metrics related to video playback quality.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+

```swift
class AVVideoPerformanceMetrics
```

## Topics

### Inspecting metrics

- [`numberOfCorruptedFrames`](avvideoperformancemetrics/numberofcorruptedframes.md) — The total number of corrupted frames.
- [`numberOfDroppedFrames`](avvideoperformancemetrics/numberofdroppedframes.md) — The total number of frames the system drops prior to decoding or from missing the display deadline.
- [`numberOfFramesDisplayedUsingOptimizedCompositing`](avvideoperformancemetrics/numberofframesdisplayedusingoptimizedcompositing.md) — The total number of full screen frames rendered in a special power-efficient mode that didn’t require compositing with other UI elements.
- [`totalAccumulatedFrameDelay`](avvideoperformancemetrics/totalaccumulatedframedelay.md) — The accumulated amount of time between the prescribed presentation times of displayed video frames and their actual time of display.
- [`totalNumberOfFrames`](avvideoperformancemetrics/totalnumberofframes.md) — The total number of frames that display if no frames drop.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metrics

- [`AVMetrics`](avmetrics.md) — An asynchronous stream of metric information.
- [`AVMergedMetrics`](avmergedmetrics.md) — An asynchronous stream of metric information from different publishers.
- [`AVMetricEventStreamPublisher`](avmetriceventstreampublisher.md) — A type for objects that publish metric events to the event stream.
- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.
- [`AVMetricErrorEvent`](avmetricerrorevent.md) — An object that represents a metric event when an error occurs.
- [Metric event types](metric-event-types.md)
