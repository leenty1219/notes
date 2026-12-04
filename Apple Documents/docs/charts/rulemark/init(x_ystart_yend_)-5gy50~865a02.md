---
title: "init(x:yStart:yEnd:)"
path: /documentation/charts/rulemark/init(x:ystart:yend:)-5gy50
url: https://developer.apple.com/documentation/charts/rulemark/init(x:ystart:yend:)-5gy50
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(x:yStart:yEnd:)

*Initializer*

Creates a vertical rule mark with an x encoding and y interval encoding.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init<X, Y>(x: PlottableValue<X>, yStart: PlottableValue<Y>, yEnd: PlottableValue<Y>) where X : Plottable, Y : Plottable
```

## Parameters

- `x`: The value plotted with x.
- `yStart`: The value plotted with y start.
- `yEnd`: The value plotted with y end.

### Discussion

Use this initializer to create a vertical line at y positions from `yStart` to `yEnd` to an x position:

```swift
Chart(data) {
    RuleMark(
        x: .value("Pollen Source", $0.source),
        yStart: .value("Start Date", $0.startDate),
        yEnd: .value("End Date", $0.endDate)
    )
}
```

![Vertical rule chart with y-axis showing the month in the year 2020 starting with January and ending with December, and with x-axis showing a pollen source: Trees, Grass, and Weeds. There are 4 rules. 2 for Trees 1 starting in January and going until the end of September and 1 spanning December, 1 for Grass starting in March and going until the end of August, and 1 for Weeds starting in April and going until the end of November.](https://developer.apple.com/images/com.apple.Charts/LineSegmentMarkSwift.LineSegmentMarkVerticalLineSegmentChart@2x.png)

See [`RuleMark`](../rulemark.md) for the setup of the structure that contains the `startDate`, `endDate`, and `source` properties.
