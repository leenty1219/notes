---
title: "captureDevicePointConverted(fromLayerPoint:)"
path: /documentation/avfoundation/avcapturevideopreviewlayer/capturedevicepointconverted(fromlayerpoint:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/capturedevicepointconverted(fromlayerpoint:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# captureDevicePointConverted(fromLayerPoint:)

*Instance Method*

Converts a point from layer coordinates to the coordinate space of the capture device.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
func captureDevicePointConverted(fromLayerPoint pointInLayer: CGPoint) -> CGPoint
```

## Parameters

- `pointInLayer`: A point in layer coordinates to convert.

## Return Value

A point in capture device coordinates.

## Discussion

A capture device’s [`focusPointOfInterest`](../avcapturedevice/focuspointofinterest.md) and [`exposurePointOfInterest`](../avcapturedevice/exposurepointofinterest.md) properties provide a [`CGPoint`](../../corefoundation/cgpoint.md) value where `{0,0}` represents the top-left and `{1,1}` represents the bottom-right of the unrotated image.

The conversion performed by this method takes the layer’s frame size and its [`videoGravity`](videogravity.md) into consideration.

## See Also

### Converting between coordinate spaces

- [`layerPointConverted(fromCaptureDevicePoint:)`](layerpointconverted(fromcapturedevicepoint_)~6b28c0.md) — Converts a point from the coordinate space of the capture device to the coordinate space of the layer.
- [`layerRectConverted(fromMetadataOutputRect:)`](layerrectconverted(frommetadataoutputrect_)~140de0.md) — Converts a rectangle from metadata output coordinates to the coordinate space of the layer.
- [`metadataOutputRectConverted(fromLayerRect:)`](metadataoutputrectconverted(fromlayerrect_)~fbaf4f.md) — Converts a rectangle from layer coordinates to the coordinate space of the metadata output.
- [`transformedMetadataObject(for:)`](transformedmetadataobject(for_)~d835c9.md) — Converts a metadata object’s visual properties to layer coordinates.
