---
title: "horizontalAccuracy"
path: /documentation/corelocation/clvisit/horizontalaccuracy
url: https://developer.apple.com/documentation/corelocation/clvisit/horizontalaccuracy
kind: property
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# horizontalAccuracy

*Instance Property*

The horizontal accuracy (in meters) of the specified coordinate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var horizontalAccuracy: CLLocationAccuracy { get }
```

## Discussion

The latitude and longitude specified by the [`coordinate`](coordinate.md) property identify the center of the circle, and this value indicates the radius of that circle.

## See Also

### Getting the location

- [`coordinate`](coordinate.md) — The geographical coordinate information.
