---
title: "convertToUserSpace(_:)"
path: /documentation/coregraphics/cgcontext/converttouserspace(_:)-1hk5r
url: https://developer.apple.com/documentation/coregraphics/cgcontext/converttouserspace(_:)-1hk5r
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# convertToUserSpace(_:)

*Instance Method*

Returns a rectangle that is transformed from device space coordinate to user space coordinates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func convertToUserSpace(_ rect: CGRect) -> CGRect
```

## Parameters

- `rect`: The rectangle, in device space coordinates, to transform.

## Return Value

The rectangle in user space coordinates.

## Discussion

In general, affine transforms do not preserve rectangles. As a result, this function returns the smallest rectangle that contains the transformed corner points of the rectangle.

## See Also

### Converting Between Coordinate Spaces

- [`userSpaceToDeviceSpaceTransform`](userspacetodevicespacetransform.md) — Returns an affine transform that maps user space coordinates to device space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-53m7u~fc6e84.md) — Returns a point that is transformed from user space coordinates to device space coordinates.
- [`convertToUserSpace(_:)`](converttouserspace(__)-3mtg3~d12b0d.md) — Returns a point that is transformed from device space coordinates to user space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-91x5g~d9b91e.md) — Returns a rectangle that is transformed from user space coordinate to device space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-224h2~4069d0.md) — Returns a size that is transformed from user space coordinates to device space coordinates.
- [`convertToUserSpace(_:)`](converttouserspace(__)-693ur~bac744.md) — Returns a size that is transformed from device space coordinates to user space coordinates.
