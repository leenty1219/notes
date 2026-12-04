---
title: "init(data:desiredCount:minimumStride:)"
path: /documentation/charts/numberbins/init(data:desiredcount:minimumstride:)-3txi5
url: https://developer.apple.com/documentation/charts/numberbins/init(data:desiredcount:minimumstride:)-3txi5
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(data:desiredCount:minimumStride:)

*Initializer*

Automatically determine the bins from data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(data: [Value], desiredCount: Int? = nil, minimumStride: Value = 0) where Value : BinaryFloatingPoint
```

## Parameters

- `data`: The given data values.
- `desiredCount`: The desired number of bins for the given data. If `nil`, infer the number of bins automatically from data using [Scott’s normal reference rule](https://doi.org/10.1093/biomet/66.3.605) capped at 200.
- `minimumStride`: The minimum allowed bin size.

## Return Value

The inferred bins.
