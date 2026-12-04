---
title: "init(_:xStart:xEnd:yStart:yEnd:)"
path: /documentation/charts/barplot/init(_:xstart:xend:ystart:yend:)-862wn
url: https://developer.apple.com/documentation/charts/barplot/init(_:xstart:xend:ystart:yend:)-862wn
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:xStart:xEnd:yStart:yEnd:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data, Y>(_ data: Data, xStart: KeyPath<BarPlot<Content>.DataElement, CGFloat>, xEnd: KeyPath<BarPlot<Content>.DataElement, CGFloat>, yStart: PlottableProjection<BarPlot<Content>.DataElement, Y>, yEnd: PlottableProjection<BarPlot<Content>.DataElement, Y>) where Content == VectorizedBarPlotContent<Data>, Data : RandomAccessCollection, Y : Plottable
```

## See Also

### Plotting bars from a collection

- [`init(_:x:y:width:height:stacking:)`](init(__x_y_width_height_stacking_)~c48585.md)
- [`init(_:x:yStart:yEnd:width:)`](init(__x_ystart_yend_width_)~f540f7.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](init(__x_ystart_yend_width_stacking_)-2mtih~04c688.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](init(__x_ystart_yend_width_stacking_)-680hw~72c0ef.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](init(__xstart_xend_y_height_stacking_)-16tou~be5a42.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](init(__xstart_xend_y_height_stacking_)-2x0yx~235c89.md)
- [`init(_:xStart:xEnd:y:height:)`](init(__xstart_xend_y_height_)~821e94.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-48su5~e23ca3.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-mtdv~1640c2.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-raqh~2ac7f7.md)
