---
title: "init(_:x:y:series:stacking:)"
path: /documentation/charts/areaplot/init(_:x:y:series:stacking:)
url: https://developer.apple.com/documentation/charts/areaplot/init(_:x:y:series:stacking:)
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:x:y:series:stacking:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data>(_ data: Data, x: PlottableProjection<AreaPlot<Content>.DataElement, some Plottable>, y: PlottableProjection<AreaPlot<Content>.DataElement, some Plottable>, series: PlottableProjection<AreaPlot<Content>.DataElement, some Plottable>, stacking: MarkStackingMethod = .standard) where Content == VectorizedAreaPlotContent<Data>, Data : RandomAccessCollection
```

## See Also

### Plotting areas from a collection

- [`init(_:x:y:stacking:)`](init(__x_y_stacking_)~a813c2.md)
- [`init(_:xStart:xEnd:y:)`](init(__xstart_xend_y_)~3f5ff3.md)
- [`init(_:xStart:xEnd:y:series:)`](init(__xstart_xend_y_series_)~5a5315.md)
- [`init(_:x:yStart:yEnd:)`](init(__x_ystart_yend_)~705f2c.md)
- [`init(_:x:yStart:yEnd:series:)`](init(__x_ystart_yend_series_)~75bf3d.md)
