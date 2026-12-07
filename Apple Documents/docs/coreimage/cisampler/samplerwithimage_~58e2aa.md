---
title: "samplerWithImage:"
path: /documentation/coreimage/cisampler/samplerwithimage:
url: https://developer.apple.com/documentation/coreimage/cisampler/samplerwithimage:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# samplerWithImage:

*Type Method*

Creates and returns a sampler that references an image.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) samplerWithImage:(CIImage *) im;
```

## Parameters

- `im`: The image that you want the sampler to reference.

## Return Value

A sampler object that references the image specified by the `im` argument.

## See Also

### Related Documentation

- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)

### Creating a Sampler

- [`samplerWithImage:keysAndValues:`](samplerwithimage_keysandvalues_~516bc6.md) — Creates and returns a sampler that references an image using options specified as key-value pairs.
- [`samplerWithImage:options:`](samplerwithimage_options_~7ec5cb.md) — Creates and returns a sampler that references an image using options specified in a dictionary.
