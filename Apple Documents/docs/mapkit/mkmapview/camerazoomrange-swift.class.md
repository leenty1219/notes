---
title: "MKMapView.CameraZoomRange"
path: /documentation/mapkit/mkmapview/camerazoomrange-swift.class
url: https://developer.apple.com/documentation/mapkit/mkmapview/camerazoomrange-swift.class
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# MKMapView.CameraZoomRange

*Class*

A camera zoom range that limits the distances to which the user can zoom.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class CameraZoomRange
```

## Overview

Create a camera zoom range to limit the distance to which the user can zoom. After you create the camera zoom range, you can apply it to multiple map views. If you don’t create a camera zoom range, your map view allows the user to zoom to MapKit’s capabilities.

## Topics

### Creating a camera zoom range

- [`init(minCenterCoordinateDistance:maxCenterCoordinateDistance:)`](camerazoomrange-swift.class/init(mincentercoordinatedistance_maxcentercoordinatedistance_)~b85dea.md) — Create a camera zoom range by specifying a minimum and maximum distance from your map view’s center coordinates, measured in meters.
- [`init(minCenterCoordinateDistance:)`](camerazoomrange-swift.class/init(mincentercoordinatedistance_)~676f7e.md) — Create a camera zoom range by specifying the minimum distance from your map view’s center coordinate, measured in meters.
- [`init(maxCenterCoordinateDistance:)`](camerazoomrange-swift.class/init(maxcentercoordinatedistance_)~f9afe8.md) — Create a camera zoom range by specifying the maximum distance from your map view’s center coordinate, measured in meters.
- [`MKMapCameraZoomDefault`](../mkmapcamerazoomdefault.md) — A constant value used to represent the default value for zooming in or out on a map.

### Accessing zoom range values

- [`maxCenterCoordinateDistance`](camerazoomrange-swift.class/maxcentercoordinatedistance.md) — The maximum distance of the camera to the center of the map, measured in meters.
- [`minCenterCoordinateDistance`](camerazoomrange-swift.class/mincentercoordinatedistance.md) — The minimum distance of the camera to the center of the map, measured in meters.

### Initializers

- [`init(coder:)`](camerazoomrange-swift.class/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Constraining the map view

- [`setCameraBoundary(_:animated:)`](setcameraboundary(__animated_)~f30d77.md) — Sets the camera boundary for the map view, specifying whether to use animation.
- [`cameraBoundary`](cameraboundary-swift.property.md) — The boundary of the area within which the map view’s center needs to remain.
- [`setCameraZoomRange(_:animated:)`](setcamerazoomrange(__animated_)~1c2e23.md) — Sets the camera zoom range for the map view, specifying whether to use animation.
- [`cameraZoomRange`](camerazoomrange-swift.property.md) — The zoom range to apply to the map view.
- [`MKMapView.CameraBoundary`](cameraboundary-swift.class.md) — A boundary of an area within which the map’s center needs to remain.
