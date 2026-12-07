---
title: "includes(_:)"
path: /documentation/mapkit/mkpointofinterestfilter/includes(_:)
url: https://developer.apple.com/documentation/mapkit/mkpointofinterestfilter/includes(_:)
kind: method
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# includes(_:)

*Instance Method*

Returns a Boolean value indicating whether the filter includes the point of interest category.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func includes(_ category: MKPointOfInterestCategory) -> Bool
```

## Parameters

- `category`: A point of interest category that the method checks for inclusion in the filter.

## Return Value

`true` if the filter includes the point of interest category; otherwise, `false`.

## See Also

### Querying filter behavior

- [`excludes(_:)`](excludes(__)~b0de2c.md) — Returns a Boolean value indicating whether the filter excludes the point of interest category.
