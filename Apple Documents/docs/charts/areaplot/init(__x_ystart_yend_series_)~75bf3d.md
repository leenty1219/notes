---
title: "init(_:x:yStart:yEnd:series:)"
path: /documentation/charts/areaplot/init(_:x:ystart:yend:series:)
url: https://developer.apple.com/documentation/charts/areaplot/init(_:x:ystart:yend:series:)
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:x:yStart:yEnd:series:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data, Y>(_ data: Data, x: PlottableProjection<AreaPlot<Content>.DataElement, some Plottable>, yStart: PlottableProjection<AreaPlot<Content>.DataElement, Y>, yEnd: PlottableProjection<AreaPlot<Content>.DataElement, Y>, series: PlottableProjection<AreaPlot<Content>.DataElement, some Plottable>) where Content == VectorizedAreaPlotContent<Data>, Data : RandomAccessCollection, Y : Plottable
```

## See Also

### Plotting areas from a collection

- [`init(_:x:y:stacking:)`](init(__x_y_stacking_)~a813c2.md)
- [`init(_:x:y:series:stacking:)`](init(__x_y_series_stacking_)~0c9ec4.md)
- [`init(_:xStart:xEnd:y:)`](init(__xstart_xend_y_)~3f5ff3.md)
- [`init(_:xStart:xEnd:y:series:)`](init(__xstart_xend_y_series_)~5a5315.md)
- [`init(_:x:yStart:yEnd:)`](init(__x_ystart_yend_)~705f2c.md)
