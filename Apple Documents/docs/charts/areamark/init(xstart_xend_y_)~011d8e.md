---
title: "init(xStart:xEnd:y:)"
path: /documentation/charts/areamark/init(xstart:xend:y:)
url: https://developer.apple.com/documentation/charts/areamark/init(xstart:xend:y:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(xStart:xEnd:y:)

*Initializer*

Creates an area mark that plots values with a horizontal interval.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init<X, Y>(xStart: PlottableValue<X>, xEnd: PlottableValue<X>, y: PlottableValue<Y>) where X : Plottable, Y : Plottable
```

## Parameters

- `xStart`: The starting horizontal position for the mark.
- `xEnd`: The ending horizontal position for the mark.
- `y`: The vertical position for the mark.

## Discussion

Use this initializer to create a range area chart with horizontal intervals. For example you can create a region that encompasses all the temperatures over the course of a day, across a number of days:

```swift
Chart(data) { day in
    AreaMark(
        xStart: .value("Minimum Temperature", minimumTemperature),
        xEnd: .value("Maximum Temperature", day.maximumTemperature),
        y: .value("Date", day.date)
    )
}
```

![A chart that shows month names on the y-axis, ranging from January to October, and a number in the range 0 to 80 on the x-axis. A solid blue region spans the chart from top to bottom. The region is close to the middle of the x-axis on either end, and closer to the right of the chart in the middle. The region is thinner at the ends and thicker in the middle.](https://developer.apple.com/images/com.apple.Charts/AreaMark-6-macOS@2x.png)

If you want to plot values that have a vertical interval, use [`init(x:yStart:yEnd:)`](init(x_ystart_yend_)~ad218d.md) instead.

## See Also

### Creating a range area chart

- [`init(x:yStart:yEnd:)`](init(x_ystart_yend_)~ad218d.md) — Creates an area mark that plots values with a vertical interval.
- [`init(x:yStart:yEnd:series:)`](init(x_ystart_yend_series_)~c7f0ff.md) — Creates an area mark that plots values with a vertical interval and associates it with the specified series.
- [`init(xStart:xEnd:y:series:)`](init(xstart_xend_y_series_)~341f40.md) — Creates an area mark that plots values with a horizontal interval and associates it with the specified series.
