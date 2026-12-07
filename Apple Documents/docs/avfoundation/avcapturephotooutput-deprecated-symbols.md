---
title: "Deprecated symbols"
path: /documentation/avfoundation/avcapturephotooutput-deprecated-symbols
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput-deprecated-symbols
kind: collectionGroup
module: AVFoundation
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Getting formatted output

- [`jpegPhotoDataRepresentation(forJPEGSampleBuffer:previewPhotoSampleBuffer:)`](avcapturephotooutput/jpegphotodatarepresentation(forjpegsamplebuffer_previewphotosamplebuffer_)~41930f.md) — Returns data in JPEG format corresponding to the captured photo in the specified sample buffer. *(deprecated)*
- [`dngPhotoDataRepresentation(forRawSampleBuffer:previewPhotoSampleBuffer:)`](avcapturephotooutput/dngphotodatarepresentation(forrawsamplebuffer_previewphotosamplebuffer_)~c38fee.md) — Returns data in digital negative (DNG) format corresponding to the captured RAW photo in the specified sample buffer. *(deprecated)*

### Configuring dual camera capture

- [`isDualCameraFusionSupported`](avcapturephotooutput/isdualcamerafusionsupported.md) — A Boolean value indicating whether the capture output currently supports automatically combining image data on a dual camera device. *(deprecated)*
- [`isDualCameraDualPhotoDeliverySupported`](avcapturephotooutput/isdualcameradualphotodeliverysupported.md) — A Boolean value indicating whether the capture output currently supports simultaneous photo capture with both cameras on a dual-camera device. *(deprecated)*
- [`isDualCameraDualPhotoDeliveryEnabled`](avcapturephotooutput/isdualcameradualphotodeliveryenabled.md) — A Boolean value that specifies whether to configure the capture pipeline for simultaneous photo capture with both cameras on a dual-camera device. *(deprecated)*

### Configuring high-resolution still capture

- [`isHighResolutionCaptureEnabled`](avcapturephotooutput/ishighresolutioncaptureenabled.md) — A Boolean value that specifies whether to configure the capture pipeline for high resolution still image capture. *(deprecated)*

### Monitoring the visible scene

- [`isStillImageStabilizationScene`](avcapturephotooutput/isstillimagestabilizationscene.md) — A Boolean value indicating whether the scene currently being previewed by the camera warrants image stabilization. *(deprecated)*

### Determining available settings

- [`isStillImageStabilizationSupported`](avcapturephotooutput/isstillimagestabilizationsupported.md) — A Boolean value indicating whether the capture output currently supports automatic stabilization for still image capture. *(deprecated)*
