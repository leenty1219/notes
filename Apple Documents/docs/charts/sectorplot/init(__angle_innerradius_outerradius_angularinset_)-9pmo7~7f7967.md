---
title: "init(_:angle:innerRadius:outerRadius:angularInset:)"
path: /documentation/charts/sectorplot/init(_:angle:innerradius:outerradius:angularinset:)-9pmo7
url: https://developer.apple.com/documentation/charts/sectorplot/init(_:angle:innerradius:outerradius:angularinset:)-9pmo7
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:angle:innerRadius:outerRadius:angularInset:)

*Initializer*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<Data>(_ data: Data, angle: PlottableProjection<SectorPlot<Content>.DataElement, some Plottable>, innerRadius: MarkDimensions<SectorPlot<Content>.DataElement> = .automatic, outerRadius: MarkDimensions<SectorPlot<Content>.DataElement> = .automatic, angularInset: KeyPath<SectorPlot<Content>.DataElement, CGFloat>) where Content == VectorizedSectorPlotContent<Data>, Data : RandomAccessCollection
```

## See Also

### Plotting sectors from a collection

- [`init(_:angle:innerRadius:outerRadius:angularInset:)`](init(__angle_innerradius_outerradius_angularinset_)-1ed01~037583.md)
