---
title: "preferredLocale"
path: /documentation/mapkit/mkreversegeocodingrequest/preferredlocale
url: https://developer.apple.com/documentation/mapkit/mkreversegeocodingrequest/preferredlocale
kind: property
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# preferredLocale

*Instance Property*

A value that indicates the preferred locale for the addresses the request returns, or `nil` if the framework should use the device locale.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var preferredLocale: Locale? { get set }
```

## See Also

### Getting information about map items and the reverse geocoder’s locale’

- [`getMapItems(completionHandler:)`](getmapitems(completionhandler_)~2f971b.md) — Returns the map items relevant to the reverse geocoded location.
