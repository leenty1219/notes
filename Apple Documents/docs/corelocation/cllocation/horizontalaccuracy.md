---
title: "horizontalAccuracy"
path: /documentation/corelocation/cllocation/horizontalaccuracy
url: https://developer.apple.com/documentation/corelocation/cllocation/horizontalaccuracy
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# horizontalAccuracy

*Instance Property*

The radius of uncertainty for the location, measured in meters.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var horizontalAccuracy: CLLocationAccuracy { get }
```

## Discussion

The location’s latitude and longitude identify the center of the circle, and this value indicates the radius of that circle. A negative value indicates that the latitude and longitude are invalid.

### Special Considerations

In iOS, this property is declared as `nonatomic`. In macOS, it is declared as `atomic`.

## See Also

### Getting the location accuracy

- [`verticalAccuracy`](verticalaccuracy.md) — The validity of the altitude values, and their estimated uncertainty, measured in meters.
- [`CLLocationAccuracy`](../cllocationaccuracy.md) — The accuracy of a geographical coordinate.
