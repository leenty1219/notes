---
title: "SectorMark"
path: /documentation/charts/sectormark
url: https://developer.apple.com/documentation/charts/sectormark
kind: struct
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# SectorMark

*Structure*

A sector of a pie or donut chart, which shows how individual categories make up a meaningful total.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@MainActor @preconcurrency struct SectorMark
```

## Overview

The relative size of per-category values that make up the total value are mapped to the angular sizes of the sectors.

To ensure that the visualization is easy to read, design pie or donut charts with no more than 5-7 sectors. Sum any remaining values into an “Other” group if necessary, or consider horizontal bar charts, which can scale to many bars, are easy to label with categories, and let users compare items more accurately.

Make sure that your data contains only positive values. Also, very small proportions may not be discernible in the chart, especially if an angular inset is specified.

### Create a pie chart with sector marks

To visualize the ratio of values to the total that they collectively add up to, specify the values, most often ordered by decreasing value. If needed, add an “Other” group as the last item.

```swift
let data = [
    (name: "Cachapa", sales: 9631),
    (name: "Crêpe", sales: 6959),
    (name: "Injera", sales: 4891),
    (name: "Jian Bing", sales: 2506),
    (name: "American", sales: 1777),
    (name: "Dosa", sales: 625),
]

var body: some View {
    Chart(data, id: \.name) { name, sales in
        SectorMark(angle: .value("Value", sales))
            .foregroundStyle(by: .value("Product category", name))
    }
}
```

### Create and style a donut chart with sector marks

The inner and outer radii can be customized for your design. A non-zero inner radius yields a donut chart. A small angular inset helps accessibility and readability by adding contrast between sectors, which is useful for pie and donut charts. Limit the size of the angular inset and corner radius to small values to avoid distorting the shape and relative size of the sectors.

```swift
var body: some View {
    Chart(data, id: \.name) { name, sales in
        SectorMark(
            angle: .value("Value", sales),
            innerRadius: .ratio(0.618),
            outerRadius: .inset(10),
            angularInset: 1
        )
        .cornerRadius(4)
        .foregroundStyle(by: .value("Product category", name))
    }
}
```

## Topics

### Initializers

- [`init(angle:innerRadius:outerRadius:angularInset:)`](sectormark/init(angle_innerradius_outerradius_angularinset_)~a7aaee.md) — Creates a sector mark, which uses the angular size to represent the proportion of the value to the sum of all values.

## Relationships

### Conforms To

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Marks

- [`AreaMark`](areamark.md) — Chart content that represents data using the area of one or more regions.
- [`LineMark`](linemark.md) — Chart content that represents data using a sequence of connected line segments.
- [`PointMark`](pointmark.md) — Chart content that represents data using points.
- [`RectangleMark`](rectanglemark.md) — Chart content that represents data using rectangles.
- [`RuleMark`](rulemark.md) — Chart content that represents data using a single horizontal or vertical rule.
- [`BarMark`](barmark.md) — Chart content that represents data using bars.
