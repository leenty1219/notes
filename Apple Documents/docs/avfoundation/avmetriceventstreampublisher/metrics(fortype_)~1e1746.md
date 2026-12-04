---
title: "metrics(forType:)"
path: /documentation/avfoundation/avmetriceventstreampublisher/metrics(fortype:)
url: https://developer.apple.com/documentation/avfoundation/avmetriceventstreampublisher/metrics(fortype:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# metrics(forType:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func metrics<MetricEvent>(forType metricType: MetricEvent.Type) -> AVMetrics<MetricEvent> where MetricEvent : AVMetricEvent
```

## See Also

### Getting the metrics

- [`allMetrics()`](allmetrics().md)
