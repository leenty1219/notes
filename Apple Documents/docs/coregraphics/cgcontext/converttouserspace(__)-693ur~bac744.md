---
title: "convertToUserSpace(_:)"
path: /documentation/coregraphics/cgcontext/converttouserspace(_:)-693ur
url: https://developer.apple.com/documentation/coregraphics/cgcontext/converttouserspace(_:)-693ur
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# convertToUserSpace(_:)

*Instance Method*

Returns a size that is transformed from device space coordinates to user space coordinates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func convertToUserSpace(_ size: CGSize) -> CGSize
```

## Parameters

- `size`: The size, in device space coordinates, to transform.

## Return Value

The size in user space coordinates.

## See Also

### Converting Between Coordinate Spaces

- [`userSpaceToDeviceSpaceTransform`](userspacetodevicespacetransform.md) — Returns an affine transform that maps user space coordinates to device space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-53m7u~fc6e84.md) — Returns a point that is transformed from user space coordinates to device space coordinates.
- [`convertToUserSpace(_:)`](converttouserspace(__)-3mtg3~d12b0d.md) — Returns a point that is transformed from device space coordinates to user space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-91x5g~d9b91e.md) — Returns a rectangle that is transformed from user space coordinate to device space coordinates.
- [`convertToUserSpace(_:)`](converttouserspace(__)-1hk5r~926a8d.md) — Returns a rectangle that is transformed from device space coordinate to user space coordinates.
- [`convertToDeviceSpace(_:)`](converttodevicespace(__)-224h2~4069d0.md) — Returns a size that is transformed from user space coordinates to device space coordinates.
