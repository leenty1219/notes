---
title: "CVMetalBufferGetBuffer(_:)"
path: /documentation/corevideo/cvmetalbuffergetbuffer(_:)
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffergetbuffer(_:)
kind: func
module: Core Video
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# CVMetalBufferGetBuffer(_:)

*Function*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func CVMetalBufferGetBuffer(_ buffer: CVMetalBuffer) -> (any MTLBuffer)?
```

## Parameters

- `buffer`: Target CVMetalBuffer

## Return Value

Metal buffer

## Discussion

Returns the Metal MTLBuffer object of the CVMetalBufferRef

## See Also

### Functions

- [`CVMetalBufferCacheCreate(_:_:_:_:)`](cvmetalbuffercachecreate(________)~3c7548.md)
- [`CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)`](cvmetalbuffercachecreatebufferfromimage(________)~510b5e.md)
- [`CVMetalBufferCacheFlush(_:_:)`](cvmetalbuffercacheflush(____)~5cd3bd.md)
- [`CVMetalBufferCacheGetTypeID()`](cvmetalbuffercachegettypeid().md)
- [`CVMetalBufferGetTypeID()`](cvmetalbuffergettypeid().md)
