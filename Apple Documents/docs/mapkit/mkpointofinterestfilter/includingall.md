---
title: "includingAll"
path: /documentation/mapkit/mkpointofinterestfilter/includingall
url: https://developer.apple.com/documentation/mapkit/mkpointofinterestfilter/includingall
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# includingAll

*Type Property*

A filter that includes all point of interest categories.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var includingAll: MKPointOfInterestFilter { get }
```

## Discussion

You can use [`includingAll`](includingall.md)  to include all points of interest in your map view without listing all the categories individually.

## See Also

### Creating filters

- [`excludingAll`](excludingall.md) — A filter that excludes all point of interest categories.
- [`init(excluding:)`](init(excluding_)~c4b0ea.md) — Initialize the point of interest filter with a list of categories to exclude.
- [`init(including:)`](init(including_)~36123f.md) — Initialize the point of interest filter with a list of categories to include.
