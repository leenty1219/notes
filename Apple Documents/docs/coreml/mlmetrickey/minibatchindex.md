---
title: "miniBatchIndex"
path: /documentation/coreml/mlmetrickey/minibatchindex
url: https://developer.apple.com/documentation/coreml/mlmetrickey/minibatchindex
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# miniBatchIndex

*Type Property*

The key you use to access the mini-batch index (an `Int64` value) within an epoch.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var miniBatchIndex: MLMetricKey { get }
```

## Discussion

Use this key to fetch the mini-batch index value in the [`metrics`](../mlupdatecontext/metrics.md) dictionary.

## See Also

### Getting the keys

- [`lossValue`](lossvalue.md) — The key you use to access the current loss (a `float` value).
- [`epochIndex`](epochindex.md) — The key you use to access the epoch index (an `Int64` value).
