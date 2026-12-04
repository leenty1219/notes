---
title: "AVMetricEventStreamPublisher"
path: /documentation/avfoundation/avmetriceventstreampublisher
url: https://developer.apple.com/documentation/avfoundation/avmetriceventstreampublisher
kind: protocol
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVMetricEventStreamPublisher

*Protocol*

A type for objects that publish metric events to the event stream.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AVMetricEventStreamPublisher
```

## Topics

### Getting the metrics

- [`allMetrics()`](avmetriceventstreampublisher/allmetrics().md)
- [`metrics(forType:)`](avmetriceventstreampublisher/metrics(fortype_)~1e1746.md)

## Relationships

### Conforming Types

- [`AVPlayerItem`](avplayeritem.md) — An object that models the timing and presentation state of an asset during playback.

## See Also

### Metrics

- [`AVMetrics`](avmetrics.md) — An asynchronous stream of metric information.
- [`AVMergedMetrics`](avmergedmetrics.md) — An asynchronous stream of metric information from different publishers.
- [`AVVideoPerformanceMetrics`](avvideoperformancemetrics.md) — An object that provides metrics related to video playback quality.
- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.
- [`AVMetricErrorEvent`](avmetricerrorevent.md) — An object that represents a metric event when an error occurs.
- [Metric event types](metric-event-types.md)
