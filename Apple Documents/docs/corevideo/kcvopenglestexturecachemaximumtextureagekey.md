---
title: "kCVOpenGLESTextureCacheMaximumTextureAgeKey"
path: /documentation/corevideo/kcvopenglestexturecachemaximumtextureagekey
url: https://developer.apple.com/documentation/corevideo/kcvopenglestexturecachemaximumtextureagekey
kind: var
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# kCVOpenGLESTextureCacheMaximumTextureAgeKey

*Global Variable*

By default, textures will age out after one second. Setting a maximum texture age of zero will disable the age-out mechanism completely. The [`CVOpenGLESTextureCacheFlush(_:_:)`](cvopenglestexturecacheflush(____)~fb7a61.md) function can be used to force eviction in either case.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
let kCVOpenGLESTextureCacheMaximumTextureAgeKey: CFString
```
