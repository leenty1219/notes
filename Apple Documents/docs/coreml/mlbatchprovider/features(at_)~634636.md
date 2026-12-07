---
title: "features(at:)"
path: /documentation/coreml/mlbatchprovider/features(at:)
url: https://developer.apple.com/documentation/coreml/mlbatchprovider/features(at:)
kind: method
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# features(at:)

*Instance Method*

Returns the feature provider at the given index.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func features(at index: Int) -> any MLFeatureProvider
```

## Parameters

- `index`: The index of the desired feature provider.

## Return Value

The feature provider at the given index.

## See Also

### Accessing values

- [`count`](count.md) — The number of feature providers in this batch.
