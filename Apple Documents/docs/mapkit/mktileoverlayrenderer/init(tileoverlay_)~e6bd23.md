---
title: "init(tileOverlay:)"
path: /documentation/mapkit/mktileoverlayrenderer/init(tileoverlay:)
url: https://developer.apple.com/documentation/mapkit/mktileoverlayrenderer/init(tileoverlay:)
kind: init
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# init(tileOverlay:)

*Initializer*

Initializes and returns a tile renderer with the specified overlay object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
init(tileOverlay overlay: MKTileOverlay)
```

## Parameters

- `overlay`: The tile overlay object whose contents you want to draw.

## Return Value

An initialized tile renderer object.

## Discussion

The returned renderer object works with the tile overlay object to coordinate the loading and display of its map tiles.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)
