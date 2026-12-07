---
title: "coordinateSpace3D(for:)"
path: /documentation/swiftui/geometryproxy3d/coordinatespace3d(for:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy3d/coordinatespace3d(for:)
kind: method
module: SwiftUI
platforms: "visionOS 26.0+"
---

# coordinateSpace3D(for:)

*Instance Method*

Returns a value that can be used for `CoordinateSpace3D` based coordinate conversions.

**Availability:** visionOS 26.0+

```swift
func coordinateSpace3D(for space: any CoordinateSpaceProtocol = LocalCoordinateSpace()) -> GeometryProxyCoordinateSpace3D
```

## Parameters

- `space`: The SwiftUI coordinate space to represent.
