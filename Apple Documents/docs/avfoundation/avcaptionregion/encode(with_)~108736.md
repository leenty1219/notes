---
title: "encode(with:)"
path: /documentation/avfoundation/avcaptionregion/encode(with:)
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/encode(with:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# encode(with:)

*Instance Method*

Encodes the region using the specified encoder.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func encode(with encoder: NSCoder)
```

## Parameters

- `encoder`: An encoder instance to use.

## Discussion

This method throws an exception if the caption region’s [`size`](size.md) has different units for [`width`](../avcaptionsize/width.md) and [`height`](../avcaptionsize/height.md), or if the units are unrecognizeable.

## See Also

### Processing regions

- [`mutableCopy(with:)`](mutablecopy(with_)~c79e23.md) — Creates a mutable copy of a caption region.
- [`isEqual(_:)`](isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether an object equals another.
