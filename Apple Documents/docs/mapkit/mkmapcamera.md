---
title: "MKMapCamera"
path: /documentation/mapkit/mkmapcamera
url: https://developer.apple.com/documentation/mapkit/mkmapcamera
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKMapCamera

*Class*

A virtual camera for defining the appearance of the map.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKMapCamera
```

## Overview

A camera object defines a virtual viewpoint above the map surface and affects how MapKit presents the map to the user. You use a camera object to specify the location of the camera on the map, the compass heading indicating the camera’s viewing direction, the pitch of the camera relative to the map perpendicular, and the camera’s altitude above the map. These factors create a map view with a three-dimensional perspective.

After creating an instance of this class, configure it with the desired attributes and assign it to your map view. When you assign a camera to your map view, MapKit centers the map using the value in your camera object’s [`centerCoordinate`](mkmapcamera/centercoordinate.md) property, updating the map’s own region information in the process. The map also takes the camera’s pitch and altitude into account when calculating the visible region, ensuring that the region encompasses the visible content on the map.

## Topics

### Getting a camera object

- [`init(lookingAtCenter:fromEyeCoordinate:eyeAltitude:)`](mkmapcamera/init(lookingatcenter_fromeyecoordinate_eyealtitude_)~3b36dd.md) — Returns a new camera object using the specified viewing angle information.
- [`init(lookingAtCenter:fromDistance:pitch:heading:)`](mkmapcamera/init(lookingatcenter_fromdistance_pitch_heading_)~528eed.md) — Returns a new camera object using the specified distance, pitch, and heading information.
- [`init(lookingAt:forViewSize:allowPitch:)`](mkmapcamera/init(lookingat_forviewsize_allowpitch_)~2e9d94.md) — Returns a new camera object using the specified map item, view size, and pitch.

### Configuring the viewing angle

- [`centerCoordinate`](mkmapcamera/centercoordinate.md) — The map coordinate at the center of the map view.
- [`heading`](mkmapcamera/heading.md) — The heading of the camera (in degrees) relative to true north.
- [`centerCoordinateDistance`](mkmapcamera/centercoordinatedistance.md) — The distance from the center point of the map to the camera, in meters.
- [`pitch`](mkmapcamera/pitch.md) — The viewing angle of the camera, in degrees.
- [`altitude`](mkmapcamera/altitude.md) — The altitude above the ground, in meters. *(deprecated)*

### Initializers

- [`init(coder:)`](mkmapcamera/init(coder_)~4dd5ba.md)
- [`init(lookingAtCenterCoordinate:fromDistance:pitch:heading:)`](mkmapcamera/init(lookingatcentercoordinate_fromdistance_pitch_heading_)~e699a8.md)
- [`init(lookingAtCenterCoordinate:fromEyeCoordinate:eyeAltitude:)`](mkmapcamera/init(lookingatcentercoordinate_fromeyecoordinate_eyealtitude_)~c11222.md)
- [`init(lookingAtMapItem:forViewSize:allowPitch:)`](mkmapcamera/init(lookingatmapitem_forviewsize_allowpitch_)~4d4c43.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Map customization

- [`MKCompassButton`](mkcompassbutton.md) — A specialized view that displays the compass heading for its associated map.
- [`MKScaleView`](mkscaleview.md) — A specialized view that displays the scale information for its associated map.
- [`MKZoomControl`](mkzoomcontrol.md) — A specialized view that displays and controls the zoom level of the map view.
- [`MKPitchControl`](mkpitchcontrol.md) — A specialized view that displays and controls the pitch angle of the map view.
- [`MKUserTrackingButton`](mkusertrackingbutton.md) — A specialized button that allows the user to toggle whether the map tracks to the heading the user is facing.
- [`MKUserTrackingBarButtonItem`](mkusertrackingbarbuttonitem.md) — A specialized bar button item that allows the user to toggle whether the map tracks to the heading the user is facing.
