---
title: "init(x:y:series:)"
path: /documentation/charts/linemark/init(x:y:series:)
url: https://developer.apple.com/documentation/charts/linemark/init(x:y:series:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(x:y:series:)

*Initializer*

Creates a separate line for each unique value of series.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init<X, Y, S>(x: PlottableValue<X>, y: PlottableValue<Y>, series: PlottableValue<S>) where X : Plottable, Y : Plottable, S : Plottable
```

## Parameters

- `x`: The value plotted with x.
- `y`: The value plotted with y.
- `series`: The value with which to split the line series by.

### Discussion

Use this initializer to create a multi-line chart from a single data source.

```swift
Chart(sunshineData) {
    LineMark(
        x: .value("Month", $0.date),
        y: .value("Hours of Sunshine", $0.hoursOfSunshine)
    )
    .foregroundStyle(by: .value("City", $0.city))
}
```

![Multi-series line chart with date on x-axis and hours of sunshine on y-axis. Two lines showing 12 points representing hours of sunshine in a month for  a city. Seattle: 1 74, 2 99, 3 154, 4 201, 5 247, 6 234, 7 304, 8 248, 9 197, 10 122, 11 77, 12 62 and Cupertino: 1 196, 2 204, 3 253, 4 288, 5 311, 6 342, 7 360, 8 331, 9 300, 10 246, 11 212, 12 199.](https://developer.apple.com/images/com.apple.Charts/LineMarkSwift.LineMarkMultiSeriesLineChart@2x.png)

## See Also

### Creating a line mark

- [`init(x:y:)`](init(x_y_)~0b9e13.md) — Creates a line mark.
