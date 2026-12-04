---
title: "CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection"
path: /documentation/coremedia/cmformatdescription/extensions-swift.struct/value/cameracalibrationdatalenscollection
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/extensions-swift.struct/value/cameracalibrationdatalenscollection
kind: enum
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum CameraCalibrationDataLensCollection
```

## Topics

### Structures

- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.Calibration`](cameracalibrationdatalenscollection/calibration.md)

### Enumeration Cases

- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.mono(_:)`](cameracalibrationdatalenscollection/mono(__)~cce148.md) — Lens calibration for a single camera
- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.stereo(left:right:)`](cameracalibrationdatalenscollection/stereo(left_right_)~300afd.md) — Lens calibration for stereo cameras

### Enumerations

- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.AlgorithmKind`](cameracalibrationdatalenscollection/algorithmkind.md) — Specifies the camera calibration methodology.
- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.ExtrinsicOriginSource`](cameracalibrationdatalenscollection/extrinsicoriginsource.md) — Identifies how the origin of the camera system’s extrinsics are determined.
- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.LensDomain`](cameracalibrationdatalenscollection/lensdomain.md) — Specifies the kind of lens
- [`CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection.LensRole`](cameracalibrationdatalenscollection/lensrole.md) — Specifies the particular use of the lens in the camera system (e.g., left or right for a stereo system).

## Relationships

### Conforms To

- [`RawRepresentable`](../../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
