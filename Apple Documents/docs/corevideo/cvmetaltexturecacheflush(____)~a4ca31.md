---
title: "CVMetalTextureCacheFlush(_:_:)"
path: /documentation/corevideo/cvmetaltexturecacheflush(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturecacheflush(_:_:)
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureCacheFlush(_:_:)

*Function*

Manually flushes the contents of the provided texture cache.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureCacheFlush(_ textureCache: CVMetalTextureCache, _ options: CVOptionFlags)
```

## Parameters

- `textureCache`: The texture cache object to flush.
- `options`: Options for the flush operation. This parameter is currently unused and should be `0`.

## Discussion

Texture caches automatically flush unused resources when you call the [`CVMetalTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:)`](cvmetaltexturecachecreatetexturefromimage(__________________)~176e73.md) function and on the time interval specified by [`kCVMetalTextureCacheMaximumTextureAgeKey`](kcvmetaltexturecachemaximumtextureagekey.md). Use this method when you need fine-grained control over cache contents and memory.

## See Also

### Functions

- [`CVMetalTextureCacheCreate(_:_:_:_:_:)`](cvmetaltexturecachecreate(__________)~de3d21.md) — Creates a new texture cache.
- [`CVMetalTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:)`](cvmetaltexturecachecreatetexturefromimage(__________________)~176e73.md) — Creates a Core Video Metal texture buffer from an existing image buffer.
- [`CVMetalTextureCacheGetTypeID()`](cvmetaltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a Core Video Metal texture cache.
