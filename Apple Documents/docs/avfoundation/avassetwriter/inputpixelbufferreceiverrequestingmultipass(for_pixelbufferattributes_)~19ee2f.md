---
title: "inputPixelBufferReceiverRequestingMultiPass(for:pixelBufferAttributes:)"
path: /documentation/avfoundation/avassetwriter/inputpixelbufferreceiverrequestingmultipass(for:pixelbufferattributes:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/inputpixelbufferreceiverrequestingmultipass(for:pixelbufferattributes:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# inputPixelBufferReceiverRequestingMultiPass(for:pixelBufferAttributes:)

*Instance Method*

Attaches the input to the writer and returns a tuple with an input receiver for writing pixel buffers, and an associated multi pass controller.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func inputPixelBufferReceiverRequestingMultiPass(for input: AVAssetWriterInput, pixelBufferAttributes attributes: CVPixelBufferCreationAttributes?) -> sending (AVAssetWriterInput.PixelBufferReceiver, AVAssetWriterInput.MultiPassController)
```

## Parameters

- `input`: The input to be attached to the writer.
- `attributes`: The attributes of pixel buffers that will be vended by the input provider’s pixel buffer pool.

## Return Value

A tuple with an input receiver for writing pixel buffers, and an associated multi pass controller.

## See Also

### Configuring input receivers

- [`inputReceiver(for:)`](inputreceiver(for_)~af1275.md) — Attaches the input to the writer and returns an input receiver for writing sample buffers.
- [`inputCaptionReceiver(for:)`](inputcaptionreceiver(for_)~c84305.md) — Attaches the input to the writer and returns an input receiver for writing caption data.
- [`inputCaptionReceiverRequestingMultiPass(for:)`](inputcaptionreceiverrequestingmultipass(for_)~cb2c64.md) — Attaches the input to the writer and returns a tuple with an input receiver for writing caption data, and an associated multi pass controller.
- [`inputMetadataReceiver(for:)`](inputmetadatareceiver(for_)~536fb2.md) — Attaches the input to the writer and returns an input receiver for writing timed metadata group.
- [`inputMetadataReceiverRequestingMultiPass(for:)`](inputmetadatareceiverrequestingmultipass(for_)~1cc596.md) — Attaches the input to the writer and returns a tuple with an input receiver for writing timed metadata group, and an associated multi pass controller.
- [`inputPixelBufferReceiver(for:pixelBufferAttributes:)`](inputpixelbufferreceiver(for_pixelbufferattributes_)~db4285.md) — Attaches the input to the writer and returns an input receiver for writing pixel buffers.
- [`inputReceiverRequestingMultiPass(for:)`](inputreceiverrequestingmultipass(for_)~d4182f.md) — Attaches the input to the writer and returns a tuple with an input receiver for writing sample buffers, and an associated multi pass controller.
- [`inputTaggedPixelBufferGroupReceiver(for:pixelBufferAttributes:)`](inputtaggedpixelbuffergroupreceiver(for_pixelbufferattributes_)~dbcb6a.md) — Attaches the input to the writer and returns an input receiver for writing tagged pixel buffers.
- [`inputTaggedPixelBufferGroupReceiverRequestingMultiPass(for:pixelBufferAttributes:)`](inputtaggedpixelbuffergroupreceiverrequestingmultipass(for_pixelbufferattributes_)~7fd4fd.md) — Attaches the input to the writer and returns a tuple with an input receiver for writing tagged pixel buffers, and an associated multi pass controller.
