---
title: "contentScaleFactor"
path: /documentation/mapkit/mktileoverlaypath/contentscalefactor
url: https://developer.apple.com/documentation/mapkit/mktileoverlaypath/contentscalefactor
kind: property
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# contentScaleFactor

*Instance Property*

The tile’s intended screen scale factor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var contentScaleFactor: CGFloat
```

## Discussion

This value is typically either `1.0` (for standard resolution displays) or `2.0` (for Retina displays).

## See Also

### Instance properties

- [`x`](x.md) — The index of the tile along the x-axis of the map.
- [`y`](y.md) — The index of the tile along the y-axis of the map.
- [`z`](z.md) — The index of the tile along the z-axis of the map.
