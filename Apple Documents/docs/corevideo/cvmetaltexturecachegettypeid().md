---
title: "CVMetalTextureCacheGetTypeID()"
path: /documentation/corevideo/cvmetaltexturecachegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturecachegettypeid()
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureCacheGetTypeID()

*Function*

Returns the Core Foundation type identifier for a Core Video Metal texture cache.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureCacheGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation type identifier for the `CVMetalTextureCacheRef` type.

## See Also

### Functions

- [`CVMetalTextureCacheCreate(_:_:_:_:_:)`](cvmetaltexturecachecreate(__________)~de3d21.md) — Creates a new texture cache.
- [`CVMetalTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:)`](cvmetaltexturecachecreatetexturefromimage(__________________)~176e73.md) — Creates a Core Video Metal texture buffer from an existing image buffer.
- [`CVMetalTextureCacheFlush(_:_:)`](cvmetaltexturecacheflush(____)~a4ca31.md) — Manually flushes the contents of the provided texture cache.
