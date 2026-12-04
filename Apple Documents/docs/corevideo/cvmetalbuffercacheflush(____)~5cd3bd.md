---
title: "CVMetalBufferCacheFlush(_:_:)"
path: /documentation/corevideo/cvmetalbuffercacheflush(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffercacheflush(_:_:)
kind: func
module: Core Video
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# CVMetalBufferCacheFlush(_:_:)

*Function*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func CVMetalBufferCacheFlush(_ bufferCache: CVMetalBufferCache, _ options: CVOptionFlags)
```

## Parameters

- `bufferCache`: The buffer cache object to flush
- `options`: Currently unused, set to 0.

## Discussion

Performs internal housekeeping/recycling operations

This call must be made periodically to give the buffer cache a chance to do internal housekeeping operations.

## See Also

### Functions

- [`CVMetalBufferCacheCreate(_:_:_:_:)`](cvmetalbuffercachecreate(________)~3c7548.md)
- [`CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)`](cvmetalbuffercachecreatebufferfromimage(________)~510b5e.md)
- [`CVMetalBufferCacheGetTypeID()`](cvmetalbuffercachegettypeid().md)
- [`CVMetalBufferGetBuffer(_:)`](cvmetalbuffergetbuffer(__)~aa66e0.md)
- [`CVMetalBufferGetTypeID()`](cvmetalbuffergettypeid().md)
