---
title: "layerRectConverted(fromMetadataOutputRect:)"
path: /documentation/avfoundation/avcapturevideopreviewlayer/layerrectconverted(frommetadataoutputrect:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/layerrectconverted(frommetadataoutputrect:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# layerRectConverted(fromMetadataOutputRect:)

*Instance Method*

Converts a rectangle from metadata output coordinates to the coordinate space of the layer.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
func layerRectConverted(fromMetadataOutputRect rectInMetadataOutputCoordinates: CGRect) -> CGRect
```

## Parameters

- `rectInMetadataOutputCoordinates`: A rectangle in the [`AVCaptureMetadataOutput`](../avcapturemetadataoutput.md) coordinate system.

## Return Value

A rectangle in the preview layer’s coordinate system.

## Discussion

A metadata capture output’s [`rectOfInterest`](../avcapturemetadataoutput/rectofinterest.md) a [`CGRect`](../../corefoundation/cgrect.md) value where `{0,0}` represents the top-left of the picture area, and `{1,1}` represents the bottom-right on an unrotated image.

The system takes the layer’s frame size and its [`videoGravity`](videogravity.md) into consideration when making the conversion.

## See Also

### Converting between coordinate spaces

- [`layerPointConverted(fromCaptureDevicePoint:)`](layerpointconverted(fromcapturedevicepoint_)~6b28c0.md) — Converts a point from the coordinate space of the capture device to the coordinate space of the layer.
- [`captureDevicePointConverted(fromLayerPoint:)`](capturedevicepointconverted(fromlayerpoint_)~530468.md) — Converts a point from layer coordinates to the coordinate space of the capture device.
- [`metadataOutputRectConverted(fromLayerRect:)`](metadataoutputrectconverted(fromlayerrect_)~fbaf4f.md) — Converts a rectangle from layer coordinates to the coordinate space of the metadata output.
- [`transformedMetadataObject(for:)`](transformedmetadataobject(for_)~d835c9.md) — Converts a metadata object’s visual properties to layer coordinates.
