---
title: "MKMapView.CameraBoundary"
path: /documentation/mapkit/mkmapview/cameraboundary-swift.class
url: https://developer.apple.com/documentation/mapkit/mkmapview/cameraboundary-swift.class
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# MKMapView.CameraBoundary

*Class*

A boundary of an area within which the map’s center needs to remain.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class CameraBoundary
```

## Overview

The constraints of the camera boundary restrict the center point of your map.

## Topics

### Creating a camera boundary

- [`init(coder:)`](cameraboundary-swift.class/init(coder_)~4dd5ba.md) — Creates a camera boundary using the provided coder.
- [`init(coordinateRegion:)`](cameraboundary-swift.class/init(coordinateregion_)~5cc34a.md) — Creates a camera boundary using the provided coordinate region.
- [`init(mapRect:)`](cameraboundary-swift.class/init(maprect_)~1e73b4.md) — Creates a camera boundary using the provided map rectangle.

### Accessing the boundary

- [`mapRect`](cameraboundary-swift.class/maprect.md) — The map rectangle that describes the camera boundary.
- [`region`](cameraboundary-swift.class/region.md) — The coordinate region that describes the camera boundary.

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
- [`MKMapView.CameraZoomRange`](camerazoomrange-swift.class.md) — A camera zoom range that limits the distances to which the user can zoom.
