---
title: "init(data:desiredCount:calendar:)"
path: /documentation/charts/datebins/init(data:desiredcount:calendar:)
url: https://developer.apple.com/documentation/charts/datebins/init(data:desiredcount:calendar:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(data:desiredCount:calendar:)

*Initializer*

Automatically determine the bins from data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(data: [Date], desiredCount: Int? = nil, calendar: Calendar = .autoupdatingCurrent)
```

## Parameters

- `data`: The given data values.
- `desiredCount`: The desired number of bins for the given data. If `nil`, infer the number of bins automatically from data using [Scott’s normal reference rule](https://doi.org/10.1093/biomet/66.3.605) capped at 200.

## Return Value

The inferred bins.
