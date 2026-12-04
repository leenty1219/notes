---
title: "assetReaderSampleReferenceOutputWithTrack:"
path: /documentation/avfoundation/avassetreadersamplereferenceoutput/assetreadersamplereferenceoutputwithtrack:
url: https://developer.apple.com/documentation/avfoundation/avassetreadersamplereferenceoutput/assetreadersamplereferenceoutputwithtrack:
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# assetReaderSampleReferenceOutputWithTrack:

*Type Method*

Returns a new object that supplies sample references.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetReaderSampleReferenceOutputWithTrack:(AVAssetTrack *) track;
```

## Parameters

- `track`: The track for which to provide sample references.

## Return Value

A sample rererence output object.

## See Also

### Creating a sample reference output

- [`init(track:)`](init(track_)~e047c9.md) — Creates an object that supplies sample references.
