---
title: "init(range:count:)"
path: /documentation/charts/numberbins/init(range:count:)-6hip8
url: https://developer.apple.com/documentation/charts/numberbins/init(range:count:)-6hip8
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(range:count:)

*Initializer*

Creates the given number of bins for the range. Expects that the range length is a multiple of `count` to allow uniform integer bins.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(range: ClosedRange<Value>, count: Int) where Value : BinaryInteger
```

## Parameters

- `range`: The range of the bins. The first bin starts at the lower bound of the range, and the last bin ends at the upper bound of the range.
- `count`: The exact number of bins.
