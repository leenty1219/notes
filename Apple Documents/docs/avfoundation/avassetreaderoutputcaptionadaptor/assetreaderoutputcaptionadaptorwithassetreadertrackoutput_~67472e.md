---
title: "assetReaderOutputCaptionAdaptorWithAssetReaderTrackOutput:"
path: /documentation/avfoundation/avassetreaderoutputcaptionadaptor/assetreaderoutputcaptionadaptorwithassetreadertrackoutput:
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputcaptionadaptor/assetreaderoutputcaptionadaptorwithassetreadertrackoutput:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# assetReaderOutputCaptionAdaptorWithAssetReaderTrackOutput:

*Type Method*

A class method that creates a caption adaptor that reads from a track output.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```occ
+ (instancetype) assetReaderOutputCaptionAdaptorWithAssetReaderTrackOutput:(AVAssetReaderTrackOutput *) trackOutput;
```

## Parameters

- `trackOutput`: The track output from which to read captions.

## Return Value

A new instance of [`AVAssetReaderOutputCaptionAdaptor`](../avassetreaderoutputcaptionadaptor.md).

## See Also

### Creating a caption adaptor

- [`init(assetReaderTrackOutput:)`](init(assetreadertrackoutput_)~61814d.md) — Creates a caption adaptor that reads from a track output. *(deprecated)*
