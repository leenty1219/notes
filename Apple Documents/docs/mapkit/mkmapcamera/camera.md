---
title: "camera"
path: /documentation/mapkit/mkmapcamera/camera
url: https://developer.apple.com/documentation/mapkit/mkmapcamera/camera
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# camera

*Type Method*

Returns a new camera object for you to configure.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) camera;
```

## Return Value

A new camera object.

## Discussion

You must change the values of the returned camera object before using it.

## See Also

### Getting a camera object

- [`init(lookingAtCenter:fromEyeCoordinate:eyeAltitude:)`](init(lookingatcenter_fromeyecoordinate_eyealtitude_)~3b36dd.md) — Returns a new camera object using the specified viewing angle information.
- [`init(lookingAtCenter:fromDistance:pitch:heading:)`](init(lookingatcenter_fromdistance_pitch_heading_)~528eed.md) — Returns a new camera object using the specified distance, pitch, and heading information.
- [`init(lookingAt:forViewSize:allowPitch:)`](init(lookingat_forviewsize_allowpitch_)~2e9d94.md) — Returns a new camera object using the specified map item, view size, and pitch.
