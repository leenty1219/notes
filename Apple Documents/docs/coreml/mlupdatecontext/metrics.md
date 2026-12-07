---
title: "metrics"
path: /documentation/coreml/mlupdatecontext/metrics
url: https://developer.apple.com/documentation/coreml/mlupdatecontext/metrics
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# metrics

*Instance Property*

The training metrics of the model for the update task, contained in a dictionary.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var metrics: [MLMetricKey : Any] { get }
```

## Discussion

Use the [`MLMetricKey`](../mlmetrickey.md) to access the values within the dictionary.

## See Also

### Evaluating the update

- [`MLMetricKey`](../mlmetrickey.md) — A key for the metrics dictionary in an update context.
