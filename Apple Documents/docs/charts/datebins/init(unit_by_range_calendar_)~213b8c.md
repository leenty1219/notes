---
title: "init(unit:by:range:calendar:)"
path: /documentation/charts/datebins/init(unit:by:range:calendar:)
url: https://developer.apple.com/documentation/charts/datebins/init(unit:by:range:calendar:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(unit:by:range:calendar:)

*Initializer*

Creates uniform bins covering the given range.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(unit: Calendar.Component, by stride: Int = 1, range: ClosedRange<Date>, calendar: Calendar = .autoupdatingCurrent)
```

## Parameters

- `unit`: The size of the bins.
- `stride`: The number of components for each bin.
- `range`: The range of the data the bins cover.
- `calendar`: The calendar to use.

## Return Value

The bins.
