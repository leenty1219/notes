---
title: "assetWriterInputCaptionAdaptorWithAssetWriterInput:"
path: /documentation/avfoundation/avassetwriterinputcaptionadaptor/assetwriterinputcaptionadaptorwithassetwriterinput:
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputcaptionadaptor/assetwriterinputcaptionadaptorwithassetwriterinput:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# assetWriterInputCaptionAdaptorWithAssetWriterInput:

*Type Method*

A class method that creates a new caption adaptor that writes to the specified asset writer input.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```occ
+ (instancetype) assetWriterInputCaptionAdaptorWithAssetWriterInput:(AVAssetWriterInput *) input;
```

## Parameters

- `input`: The asset writer input.

## Return Value

A new instance of [`AVAssetWriterInputCaptionAdaptor`](../avassetwriterinputcaptionadaptor.md)

## See Also

### Creating a caption adaptor

- [`init(assetWriterInput:)`](init(assetwriterinput_)~7428fa.md) — Creates a new caption adaptor that writes to the specified asset writer input. *(deprecated)*
