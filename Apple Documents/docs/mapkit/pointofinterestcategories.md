---
title: "PointOfInterestCategories"
path: /documentation/mapkit/pointofinterestcategories
url: https://developer.apple.com/documentation/mapkit/pointofinterestcategories
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# PointOfInterestCategories

*Structure*

A structure you use to define points of interest to include or exclude on a map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct PointOfInterestCategories
```

## Topics

### Creating point of interest categories

- [`init(arrayLiteral:)`](../swift/expressiblebyarrayliteral/init(arrayliteral_)~b77b41.md) — Creates an instance initialized with the given elements.

### Categories to include or exclude

- [`all`](pointofinterestcategories/all.md) — A list of all points of interest categories, both included and excluded.
- [`excludingAll`](pointofinterestcategories/excludingall.md) — A list of point of interest categories to exclude from display on the map.

### Modifying the categories to include or exclude

- [`excluding(_:)`](pointofinterestcategories/excluding(__)-16bp0~b82a7a.md) — Show all points of interest except those belonging to certain categories using the array you provide.
- [`excluding(_:)`](pointofinterestcategories/excluding(__)-4jo9h~18ea6e.md) — Show all points of interest except those belonging to certain categories using the list you provide.
- [`including(_:)`](pointofinterestcategories/including(__)-22f7x~b28daf.md) — Show only points of interest belonging to certain categories from the provided array.
- [`including(_:)`](pointofinterestcategories/including(__)-6flda~db3869.md) — Show only points of interest belonging to certain categories from the provided list.

### Type aliases

- [`ArrayLiteralElement`](../swift/expressiblebyarrayliteral/arrayliteralelement.md) — The type of the elements of an array literal.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
