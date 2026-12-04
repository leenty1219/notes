---
title: "init(_:xStart:xEnd:yStart:yEnd:)"
path: /documentation/charts/rectangleplot/init(_:xstart:xend:ystart:yend:)-4g377
url: https://developer.apple.com/documentation/charts/rectangleplot/init(_:xstart:xend:ystart:yend:)-4g377
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:xStart:xEnd:yStart:yEnd:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data, X, Y>(_ data: Data, xStart: PlottableProjection<RectanglePlot<Content>.DataElement, X>, xEnd: PlottableProjection<RectanglePlot<Content>.DataElement, X>, yStart: PlottableProjection<RectanglePlot<Content>.DataElement, Y>, yEnd: PlottableProjection<RectanglePlot<Content>.DataElement, Y>) where Content == VectorizedRectanglePlotContent<Data>, Data : RandomAccessCollection, X : Plottable, Y : Plottable
```

## See Also

### Plotting rectangles from a collection

- [`init(_:x:y:width:height:)`](init(__x_y_width_height_)~a2151d.md)
- [`init(_:x:yStart:yEnd:width:)`](init(__x_ystart_yend_width_)-93op1~536e3f.md)
- [`init(_:x:yStart:yEnd:width:)`](init(__x_ystart_yend_width_)-nnvk~77294c.md)
- [`init(_:x:yStart:yEnd:width:)`](init(__x_ystart_yend_width_)-12u1b~5be91c.md)
- [`init(_:xStart:xEnd:y:height:)`](init(__xstart_xend_y_height_)-51nra~7721bf.md)
- [`init(_:xStart:xEnd:y:height:)`](init(__xstart_xend_y_height_)-8s17v~874e89.md)
- [`init(_:xStart:xEnd:y:height:)`](init(__xstart_xend_y_height_)-15ish~f86421.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-46wi0~7f2182.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-6d8yb~7cedd1.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-6uuk4~f13ac4.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-741lz~c22f56.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](init(__xstart_xend_ystart_yend_)-ir9o~fcac22.md)
