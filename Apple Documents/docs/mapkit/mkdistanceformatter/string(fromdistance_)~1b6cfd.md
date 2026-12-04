---
title: "string(fromDistance:)"
path: /documentation/mapkit/mkdistanceformatter/string(fromdistance:)
url: https://developer.apple.com/documentation/mapkit/mkdistanceformatter/string(fromdistance:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromDistance:)

*Instance Method*

Creates a string representation of the specified distance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromDistance distance: CLLocationDistance) -> String
```

## Parameters

- `distance`: The distance value that you want to convert to a string.

## Return Value

A user-readable string that describes the distance based on the formatter settings.

## See Also

### Converting distances

- [`distance(from:)`](distance(from_)~ccc13e.md) — Returns the distance value parsed from the specified string.
