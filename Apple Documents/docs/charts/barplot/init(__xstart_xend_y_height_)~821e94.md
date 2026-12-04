---
title: "init(_:xStart:xEnd:y:height:)"
path: /documentation/charts/barplot/init(_:xstart:xend:y:height:)
url: https://developer.apple.com/documentation/charts/barplot/init(_:xstart:xend:y:height:)
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:xStart:xEnd:y:height:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data, X>(_ data: Data, xStart: PlottableProjection<BarPlot<Content>.DataElement, X>, xEnd: PlottableProjection<BarPlot<Content>.DataElement, X>, y: PlottableProjection<BarPlot<Content>.DataElement, some Plottable>, height: MarkDimensions<BarPlot<Content>.DataElement> = .automatic) where Content == VectorizedBarPlotContent<Data>, Data : RandomAccessCollection, X : Plottable
```

## See Also

### Plotting bars from a collection

- [`init(_:x:y:width:height:stacking:)`](init(__x_y_width_height_stacking_)~c48585.md)
- [`init(_:x:yStart:yEnd:width:)`](init(__x_ystart_yend_width_)~f540f7.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](init(__x_ystart_yend_width_stacking_)-2mtih~04c688.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](init(__x_ystart_yend_width_stacking_)-680hw~72c0ef.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](init(__xstart_xend_y_height_stacking_)-16tou~be5a42.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](init(__xstart_xend_y_height_stacking_)-2x0yx~235c89.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-48su5~e23ca3.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-862wn~d15b7f.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-mtdv~1640c2.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-raqh~2ac7f7.md)
