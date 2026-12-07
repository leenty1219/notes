---
title: "getPixelBufferPixelFormat:"
path: /documentation/objectivec/nsobject-swift.class/getpixelbufferpixelformat:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/getpixelbufferpixelformat:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.5+ (deprecated 10.9)"
---

# getPixelBufferPixelFormat:

*Instance Method*

**Availability:** macOS 10.5+ (deprecated 10.9)

```occ
- (void) getPixelBufferPixelFormat:(OSType *) pixelFormatOut;
```

## Parameters

- `pixelFormatOut`: The pixel format to be used for the CVPixelBufferRef instances passed to renderIntoPixelBuffer:forTime:.

## Discussion

This method is optional. Called once after setVideoDataSource:, if implemented.
