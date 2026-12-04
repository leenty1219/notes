---
title: "cityWithContext"
path: /documentation/mapkit/mkaddressrepresentations/citywithcontext
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/citywithcontext
kind: property
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# cityWithContext

*Instance Property*

The city name along with the country name, to provide additional disambiguating context.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var cityWithContext: String? { get }
```

## Discussion

This returns the same value as `cityWithContext(.automatic)`.

## See Also

### Getting parts of an address

- [`cityName`](cityname.md) — The name of the city.
- [`regionName`](regionname.md) — The region name, such as “United States”.
- [`region`](region.md)
