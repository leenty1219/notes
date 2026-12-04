---
title: "AVCaptureDeferredPhotoProxy"
path: /documentation/avfoundation/avcapturedeferredphotoproxy
url: https://developer.apple.com/documentation/avfoundation/avcapturedeferredphotoproxy
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+"
---

# AVCaptureDeferredPhotoProxy

*Class*

A lightly-processed photo with data that the system may use to process and fetch a higher-resolution asset at a later time.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+

```swift
class AVCaptureDeferredPhotoProxy
```

## Overview

A photo proxy behaves like a normal [`AVCapturePhoto`](avcapturephoto.md), and approximates the look of the final rendered image. This object represents intermediate data that the system can render into a final image and ingested into the user’s photo library using the [PhotoKit](../photokit.md) framework. The intermediate data aren’t accessible by the calling process.

## Relationships

### Inherits From

- [`AVCapturePhoto`](avcapturephoto.md) — A container for image data from a photo capture output.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Photo capture

- [Capturing consistent color images](capturing-consistent-color-images.md) — Add the power of a photography studio and lighting rig to your app with the new Constant Color API.
- [Capturing still and Live Photos](capturing-still-and-live-photos.md) — Configure and capture single or multiple still images, Live Photos, and other forms of photography.
- [Capturing photos in RAW and Apple ProRAW formats](capturing-photos-in-raw-and-apple-proraw-formats.md) — Support professional photography workflows by enabling minimally processed image capture in your camera app.
- [Supporting Continuity Camera in Your Mac App](../appkit/supporting-continuity-camera-in-your-mac-app.md) — Incorporate scanned documents and pictures from a user’s iPhone, iPad, or iPod touch into your Mac app using Continuity Camera.
- [`AVCapturePhoto`](avcapturephoto.md) — A container for image data from a photo capture output.
- [`AVCapturePhotoOutput`](avcapturephotooutput.md) — A capture output for still image, Live Photos, and other photography workflows.
- [`AVCapturePhotoCaptureDelegate`](avcapturephotocapturedelegate.md) — Methods for monitoring progress and receiving results from a photo capture output.
- [`AVCapturePhotoOutputReadinessCoordinator`](avcapturephotooutputreadinesscoordinator.md) — An object that monitors changes to a photo output’s capture readiness.
- [`AVCapturePhotoOutputReadinessCoordinatorDelegate`](avcapturephotooutputreadinesscoordinatordelegate.md) — A delegate protocol to receive updates about a photo output’s capture readiness.
- [`AVCaptureStillImageOutput`](avcapturestillimageoutput.md) — A capture output for capturing still photos. *(deprecated)*
