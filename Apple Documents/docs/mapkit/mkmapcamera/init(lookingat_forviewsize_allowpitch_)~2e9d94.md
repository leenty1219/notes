---
title: "init(lookingAt:forViewSize:allowPitch:)"
path: /documentation/mapkit/mkmapcamera/init(lookingat:forviewsize:allowpitch:)
url: https://developer.apple.com/documentation/mapkit/mkmapcamera/init(lookingat:forviewsize:allowpitch:)
kind: init
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(lookingAt:forViewSize:allowPitch:)

*Initializer*

Returns a new camera object using the specified map item, view size, and pitch.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
convenience init(lookingAt mapItem: MKMapItem, forViewSize viewSize: CGSize, allowPitch: Bool)
```

## Parameters

- `mapItem`: An [`MKMapItem`](../mkmapitem.md) that indicates the location of the camera.
- `viewSize`: The view’s size.
- `allowPitch`: A Boolean value that indicates if the camera should the use map’s pitch angle.

## See Also

### Getting a camera object

- [`init(lookingAtCenter:fromEyeCoordinate:eyeAltitude:)`](init(lookingatcenter_fromeyecoordinate_eyealtitude_)~3b36dd.md) — Returns a new camera object using the specified viewing angle information.
- [`init(lookingAtCenter:fromDistance:pitch:heading:)`](init(lookingatcenter_fromdistance_pitch_heading_)~528eed.md) — Returns a new camera object using the specified distance, pitch, and heading information.
