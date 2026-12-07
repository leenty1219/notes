---
title: "including(_:)"
path: /documentation/mapkit/pointofinterestcategories/including(_:)-22f7x
url: https://developer.apple.com/documentation/mapkit/pointofinterestcategories/including(_:)-22f7x
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# including(_:)

*Type Method*

Show only points of interest belonging to certain categories from the provided array.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func including(_ categories: [MKPointOfInterestCategory]) -> PointOfInterestCategories
```

## Parameters

- `categories`: An array of point of interest categories to include.

## Return Value

Returns the points of interest to include.

## See Also

### Modifying the categories to include or exclude

- [`excluding(_:)`](excluding(__)-16bp0~b82a7a.md) — Show all points of interest except those belonging to certain categories using the array you provide.
- [`excluding(_:)`](excluding(__)-4jo9h~18ea6e.md) — Show all points of interest except those belonging to certain categories using the list you provide.
- [`including(_:)`](including(__)-6flda~db3869.md) — Show only points of interest belonging to certain categories from the provided list.
