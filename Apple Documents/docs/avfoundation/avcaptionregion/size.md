---
title: "size"
path: /documentation/avfoundation/avcaptionregion/size
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/size
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# size

*Instance Property*

The height and width of the region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var size: AVCaptionSize { get }
```

## Discussion

CEA608 closed captions limit the [`height`](../avcaptionsize/height.md) property’s value to 1 cell, except when the value of its [`scroll`](scroll-swift.property.md) property is [`AVCaptionRegion.Scroll.rollUp`](scroll-swift.enum/rollup.md). In this case, the [`height`](../avcaptionsize/height.md) property’s value must be 2, 3 or 4 cells.

> **Note**
>
>  The caption size has an unspecified height and width when the region doesn’t have width or height information.

## See Also

### Accessing the size

- [`AVCaptionSize`](../avcaptionsize.md) — A structure that defines the height and width of a caption.
