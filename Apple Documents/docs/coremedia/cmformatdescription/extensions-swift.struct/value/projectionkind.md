---
title: "CMFormatDescription.Extensions.Value.ProjectionKind"
path: /documentation/coremedia/cmformatdescription/extensions-swift.struct/value/projectionkind
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/extensions-swift.struct/value/projectionkind
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMFormatDescription.Extensions.Value.ProjectionKind

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ProjectionKind
```

## Topics

### Type Properties

- [`appleImmersiveVideo`](projectionkind/appleimmersivevideo.md) — Indicates a proprietary projection used for Apple Immersive Video.
- [`equirectangular`](projectionkind/equirectangular.md) — Indicates equirectangular projection of a 360 degree sphere to a rectangular plane, where longitude and latitude of the sphere are mapped linearly to the x,y axes of the plane.
- [`halfEquirectangular`](projectionkind/halfequirectangular.md) — Indicates half equirectangular projection of a 180 degree hemisphere to a rectangular plane, where longitude and latitude of the sphere are mapped linearly to the x,y axes of the plane
- [`parametricImmersive`](projectionkind/parametricimmersive.md) — Indicates a projection described mathematically by a model of camera lens calibration parameters. Parameters may be found in lens calibration metadata in [`cameraCalibrationDataLensCollection`](../key/cameracalibrationdatalenscollection....
- [`rectilinear`](projectionkind/rectilinear.md) — Indicates rectilinear projection. Generally less than 90 degree field of view with no barrel distortion.

## Relationships

### Conforms To

- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
