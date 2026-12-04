---
title: "kCVMetalTextureUsage"
path: /documentation/corevideo/kcvmetaltextureusage
url: https://developer.apple.com/documentation/corevideo/kcvmetaltextureusage
kind: var
module: Core Video
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# kCVMetalTextureUsage

*Global Variable*

The set of options that define how you can use a texture on the GPU.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
let kCVMetalTextureUsage: CFString
```

## Discussion

The default value is [`unknown`](../metal/mtltextureusage/unknown.md). Use only values which are valid for [`MTLTextureUsage`](../metal/mtltextureusage.md).

## See Also

### Constants

- [`kCVMetalTextureCacheMaximumTextureAgeKey`](kcvmetaltexturecachemaximumtextureagekey.md) — The length of time, in seconds, before the cache is automatically evicted.
