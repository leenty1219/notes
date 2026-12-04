---
title: "init(range:desiredCount:calendar:)"
path: /documentation/charts/datebins/init(range:desiredcount:calendar:)
url: https://developer.apple.com/documentation/charts/datebins/init(range:desiredcount:calendar:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(range:desiredCount:calendar:)

*Initializer*

Automatically determine the bins from a range of data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(range: ClosedRange<Date>, desiredCount: Int = 10, calendar: Calendar = .autoupdatingCurrent)
```

## Parameters

- `range`: The range the bins should cover.
- `desiredCount`: The desired number of bins for the given data.

## Return Value

The inferred bins.
