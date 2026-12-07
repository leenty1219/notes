---
title: "availableMetadataObjectTypes"
path: /documentation/avfoundation/avcapturemetadataoutput/availablemetadataobjecttypes
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput/availablemetadataobjecttypes
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# availableMetadataObjectTypes

*Instance Property*

An array of strings identifying the types of metadata objects that can be captured.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
var availableMetadataObjectTypes: [AVMetadataObject.ObjectType] { get }
```

## Discussion

Each string in the array corresponds to a possible value in the [`type`](../avmetadataobject/type.md) property of the [`AVMetadataObject`](../avmetadataobject.md) objects reported by the receiver. The available types are dependent on the capabilities of the [`AVCaptureInput.Port`](../avcaptureinput/port.md) to which the receiver’s connection is attached.

## See Also

### Configuring metadata capture

- [`metadataObjectTypes`](metadataobjecttypes.md) — An array of strings identifying the types of metadata objects  to process.
- [`rectOfInterest`](rectofinterest.md) — A rectangle of interest for limiting the search area for visual metadata.
- [`requiredMetadataObjectTypesForCinematicVideoCapture`](requiredmetadataobjecttypesforcinematicvideocapture.md) — The required metadata object types when Cinematic Video capture is enabled.
