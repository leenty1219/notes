---
title: "CGImageAlphaInfo.noneSkipFirst"
path: /documentation/coregraphics/cgimagealphainfo/noneskipfirst
url: https://developer.apple.com/documentation/coregraphics/cgimagealphainfo/noneskipfirst
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGImageAlphaInfo.noneSkipFirst

*Case*

There is no alpha channel. If the total size of the pixel is greater than the space required for the number of color components in the color space, the most significant bits are ignored.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case noneSkipFirst
```

## See Also

### Constants

- [`CGImageAlphaInfo.first`](first.md) — The alpha component is stored in the most significant bits of each pixel. For example, non-premultiplied ARGB.
- [`CGImageAlphaInfo.last`](last.md) — The alpha component is stored in the least significant bits of each pixel. For example, non-premultiplied RGBA.
- [`CGImageAlphaInfo.none`](none.md) — There is no alpha channel.
- [`CGImageAlphaInfo.alphaOnly`](alphaonly.md) — There is no color data, only an alpha channel.
- [`CGImageAlphaInfo.noneSkipLast`](noneskiplast.md) — There is no alpha channel.
- [`CGImageAlphaInfo.premultipliedFirst`](premultipliedfirst.md) — The alpha component is stored in the most significant bits of each pixel and the color components have already been multiplied by this alpha value. For example, premultiplied ARGB.
- [`CGImageAlphaInfo.premultipliedLast`](premultipliedlast.md) — The alpha component is stored in the least significant bits of each pixel and the color components have already been multiplied by this alpha value. For example, premultiplied RGBA.
