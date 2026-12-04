---
title: "kCMFormatDescriptionCameraCalibration_ExtrinsicOrientationQuaternion"
path: /documentation/coremedia/kcmformatdescriptioncameracalibration_extrinsicorientationquaternion
url: https://developer.apple.com/documentation/coremedia/kcmformatdescriptioncameracalibration_extrinsicorientationquaternion
kind: var
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# kCMFormatDescriptionCameraCalibration_ExtrinsicOrientationQuaternion

*Global Variable*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
let kCMFormatDescriptionCameraCalibration_ExtrinsicOrientationQuaternion: CFString
```

## Discussion

Specifies a camera’s orientation to a world or scene coordinate system. The orientation value is a unit quaternion(ix, iy, and iz) instead of the classical 3x3 matrix.

The values are in a CFArray of three CFNumbers in ix, iy, and iz order.

## See Also

### Constants

- [`kCMFormatDescriptionExtension_CameraCalibrationDataLensCollection`](kcmformatdescriptionextension_cameracalibrationdatalenscollection.md)
- [`kCMFormatDescriptionCameraCalibration_ExtrinsicOriginSource`](kcmformatdescriptioncameracalibration_extrinsicoriginsource.md)
- [`kCMFormatDescriptionCameraCalibration_IntrinsicMatrix`](kcmformatdescriptioncameracalibration_intrinsicmatrix.md)
- [`kCMFormatDescriptionCameraCalibration_IntrinsicMatrixProjectionOffset`](kcmformatdescriptioncameracalibration_intrinsicmatrixprojectionoffset.md)
- [`kCMFormatDescriptionCameraCalibration_IntrinsicMatrixReferenceDimensions`](kcmformatdescriptioncameracalibration_intrinsicmatrixreferencedimensions.md)
- [`kCMFormatDescriptionCameraCalibration_LensAlgorithmKind`](kcmformatdescriptioncameracalibration_lensalgorithmkind.md)
- [`kCMFormatDescriptionCameraCalibration_LensDistortions`](kcmformatdescriptioncameracalibration_lensdistortions.md)
- [`kCMFormatDescriptionCameraCalibration_LensDomain`](kcmformatdescriptioncameracalibration_lensdomain.md)
- [`kCMFormatDescriptionCameraCalibration_LensFrameAdjustmentsPolynomialX`](kcmformatdescriptioncameracalibration_lensframeadjustmentspolynomialx.md)
- [`kCMFormatDescriptionCameraCalibration_LensFrameAdjustmentsPolynomialY`](kcmformatdescriptioncameracalibration_lensframeadjustmentspolynomialy.md)
- [`kCMFormatDescriptionCameraCalibration_LensIdentifier`](kcmformatdescriptioncameracalibration_lensidentifier.md)
- [`kCMFormatDescriptionCameraCalibration_LensRole`](kcmformatdescriptioncameracalibration_lensrole.md)
- [`kCMFormatDescriptionCameraCalibration_RadialAngleLimit`](kcmformatdescriptioncameracalibration_radialanglelimit.md)
- [`kCMFormatDescriptionCameraCalibrationExtrinsicOriginSource_StereoCameraSystemBaseline`](kcmformatdescriptioncameracalibrationextrinsicoriginsource_stereocamerasystembaseline.md)
- [`kCMFormatDescriptionCameraCalibrationLensAlgorithmKind_ParametricLens`](kcmformatdescriptioncameracalibrationlensalgorithmkind_parametriclens.md)
