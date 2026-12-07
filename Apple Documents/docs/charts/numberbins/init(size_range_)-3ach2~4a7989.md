---
title: "init(size:range:)"
path: /documentation/charts/numberbins/init(size:range:)-3ach2
url: https://developer.apple.com/documentation/charts/numberbins/init(size:range:)-3ach2
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(size:range:)

*Initializer*

Creates uniform bins covering the given range.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(size: Value, range: ClosedRange<Value>) where Value : BinaryFloatingPoint
```

## Parameters

- `size`: The size of the bins.
- `range`: The range of the data the bins cover.

## Return Value

The bins.
