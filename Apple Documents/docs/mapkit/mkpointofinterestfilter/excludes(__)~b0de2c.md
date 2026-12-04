---
title: "excludes(_:)"
path: /documentation/mapkit/mkpointofinterestfilter/excludes(_:)
url: https://developer.apple.com/documentation/mapkit/mkpointofinterestfilter/excludes(_:)
kind: method
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# excludes(_:)

*Instance Method*

Returns a Boolean value indicating whether the filter excludes the point of interest category.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func excludes(_ category: MKPointOfInterestCategory) -> Bool
```

## Parameters

- `category`: A point of interest category that the method checks for exclusion in the filter.

## Return Value

`true` if the filter excludes the point of interest category; otherwise, `false`.

## See Also

### Querying filter behavior

- [`includes(_:)`](includes(__)~45cf49.md) — Returns a Boolean value indicating whether the filter includes the point of interest category.
