---
title: "assetWriterInputMetadataAdaptorWithAssetWriterInput:"
path: /documentation/avfoundation/avassetwriterinputmetadataadaptor/assetwriterinputmetadataadaptorwithassetwriterinput:
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputmetadataadaptor/assetwriterinputmetadataadaptorwithassetwriterinput:
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# assetWriterInputMetadataAdaptorWithAssetWriterInput:

*Type Method*

Returns a new metadata adaptor to append timed metadata groups to write to an output file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetWriterInputMetadataAdaptorWithAssetWriterInput:(AVAssetWriterInput *) input;
```

## Parameters

- `input`: The metadata input to which to append groups of timed metadata.

## Return Value

An input metadata adaptor.

## See Also

### Creating an input metadata adaptor

- [`init(assetWriterInput:)`](init(assetwriterinput_)~7428fa.md) — Creates a metadata group adaptor to append timed metadata groups to write to an output file. *(deprecated)*
