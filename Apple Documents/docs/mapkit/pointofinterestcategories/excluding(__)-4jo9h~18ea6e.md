---
title: "excluding(_:)"
path: /documentation/mapkit/pointofinterestcategories/excluding(_:)-4jo9h
url: https://developer.apple.com/documentation/mapkit/pointofinterestcategories/excluding(_:)-4jo9h
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# excluding(_:)

*Type Method*

Show all points of interest except those belonging to certain categories using the list you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func excluding(_ categories: MKPointOfInterestCategory...) -> PointOfInterestCategories
```

## Parameters

- `categories`: The points of interest categories to exclude.

## Return Value

Returns a set of point of interest categories to exclude.

## See Also

### Modifying the categories to include or exclude

- [`excluding(_:)`](excluding(__)-16bp0~b82a7a.md) — Show all points of interest except those belonging to certain categories using the array you provide.
- [`including(_:)`](including(__)-22f7x~b28daf.md) — Show only points of interest belonging to certain categories from the provided array.
- [`including(_:)`](including(__)-6flda~db3869.md) — Show only points of interest belonging to certain categories from the provided list.
