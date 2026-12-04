---
title: "init(x:yStart:yEnd:series:)"
path: /documentation/charts/areamark/init(x:ystart:yend:series:)
url: https://developer.apple.com/documentation/charts/areamark/init(x:ystart:yend:series:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(x:yStart:yEnd:series:)

*Initializer*

Creates an area mark that plots values with a vertical interval and associates it with the specified series.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init<X, Y, S>(x: PlottableValue<X>, yStart: PlottableValue<Y>, yEnd: PlottableValue<Y>, series: PlottableValue<S>) where X : Plottable, Y : Plottable, S : Plottable
```

## Parameters

- `x`: The horizontal position for the mark.
- `yStart`: The starting vertical position for the mark.
- `yEnd`: The ending vertical position for the mark.
- `series`: A series to associate the mark with.

## Discussion

The initializer behaves like [`init(x:yStart:yEnd:)`](init(x_ystart_yend_)~ad218d.md), except that you can indicate which region each interval belongs to by providing a value for the `series` input. This enables you to plot more than one region on a single chart.

To plot a series of values that have a horizontal interval, use [`init(xStart:xEnd:y:series:)`](init(xstart_xend_y_series_)~341f40.md) instead.

## See Also

### Creating a range area chart

- [`init(x:yStart:yEnd:)`](init(x_ystart_yend_)~ad218d.md) — Creates an area mark that plots values with a vertical interval.
- [`init(xStart:xEnd:y:)`](init(xstart_xend_y_)~011d8e.md) — Creates an area mark that plots values with a horizontal interval.
- [`init(xStart:xEnd:y:series:)`](init(xstart_xend_y_series_)~341f40.md) — Creates an area mark that plots values with a horizontal interval and associates it with the specified series.
