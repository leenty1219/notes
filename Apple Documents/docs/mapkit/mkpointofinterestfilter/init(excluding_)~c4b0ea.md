---
title: "init(excluding:)"
path: /documentation/mapkit/mkpointofinterestfilter/init(excluding:)
url: https://developer.apple.com/documentation/mapkit/mkpointofinterestfilter/init(excluding:)
kind: init
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(excluding:)

*Initializer*

Initialize the point of interest filter with a list of categories to exclude.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(excluding categories: [MKPointOfInterestCategory])
```

## Parameters

- `categories`: An array of categories to exclude.

## See Also

### Creating filters

- [`excludingAll`](excludingall.md) — A filter that excludes all point of interest categories.
- [`includingAll`](includingall.md) — A filter that includes all point of interest categories.
- [`init(including:)`](init(including_)~36123f.md) — Initialize the point of interest filter with a list of categories to include.
