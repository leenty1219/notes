---
title: "preferredLocale"
path: /documentation/mapkit/mkgeocodingrequest/preferredlocale
url: https://developer.apple.com/documentation/mapkit/mkgeocodingrequest/preferredlocale
kind: property
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# preferredLocale

*Instance Property*

A value that indicates the default locale the geocoder should use when processing requests.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var preferredLocale: Locale? { get set }
```

## See Also

### Getting information about the geocoder

- [`addressString`](addressstring.md) — The string used to initialize the geocoder.
- [`getMapItems(completionHandler:)`](getmapitems(completionhandler_)~2f971b.md) — Returns the map items relevant to the geocoded location.
- [`region`](region.md) — The geographic region for the framework to use as the bounds for the request; defaults to a region that covers the whole world.
