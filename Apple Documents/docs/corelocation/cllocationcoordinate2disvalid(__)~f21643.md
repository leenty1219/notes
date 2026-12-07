---
title: "CLLocationCoordinate2DIsValid(_:)"
path: /documentation/corelocation/cllocationcoordinate2disvalid(_:)
url: https://developer.apple.com/documentation/corelocation/cllocationcoordinate2disvalid(_:)
kind: func
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocationCoordinate2DIsValid(_:)

*Function*

Returns a Boolean value indicating whether the specified coordinate is valid.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CLLocationCoordinate2DIsValid(_ coord: CLLocationCoordinate2D) -> Bool
```

## Parameters

- `coord`: A coordinate containing latitude and longitude values.

## Return Value

[`true`](../swift/true.md) if the coordinate is valid or [`false`](../swift/false.md) if it is not.

## Discussion

A coordinate is considered invalid if it meets at least one of the following criteria:

- Its latitude is greater than 90 degrees or less than -90 degrees.
- Its longitude is greater than 180 degrees or less than -180 degrees.

## See Also

### Validating a coordinate

- [`kCLLocationCoordinate2DInvalid`](kcllocationcoordinate2dinvalid.md) — An invalid coordinate value.
