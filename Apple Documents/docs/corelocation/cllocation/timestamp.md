---
title: "timestamp"
path: /documentation/corelocation/cllocation/timestamp
url: https://developer.apple.com/documentation/corelocation/cllocation/timestamp
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timestamp

*Instance Property*

The time at which this location was determined.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timestamp: Date { get }
```

## Discussion

In iOS, this property is declared as `nonatomic`. In macOS, it is declared as `atomic`.

## See Also

### Getting the location attributes

- [`coordinate`](coordinate.md) — The geographical coordinate information.
- [`altitude`](altitude.md) — The altitude above mean sea level associated with a location, measured in meters.
- [`ellipsoidalAltitude`](ellipsoidalaltitude.md) — The altitude as a height above the World Geodetic System 1984 (WGS84) ellipsoid, measured in meters.
- [`CLLocationDistance`](../cllocationdistance.md) — A distance in meters from an existing location.
- [`floor`](floor.md) — The logical floor of the building in which the user is located.
- [`sourceInformation`](sourceinformation.md) — Information about the source that provides the location.
