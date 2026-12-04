---
title: "imageWithColor:"
path: /documentation/coreimage/ciimage/imagewithcolor:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithcolor:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# imageWithColor:

*Type Method*

Creates and returns an image of infinite extent whose entire content is the specified color.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (CIImage *) imageWithColor:(CIColor *) color;
```

## Parameters

- `color`: A color object.

## Return Value

The image object initialized with the color represented by the [`CIColor`](../cicolor.md) object.

## See Also

### Creating Solid Colors

- [`init(color:)`](init(color_)~2a42aa.md) — Initializes an image of infinite extent whose entire content is the specified color.
- [`black`](black.md)
- [`blue`](blue.md)
- [`clear`](clear.md)
- [`cyan`](cyan.md)
- [`gray`](gray.md)
- [`green`](green.md)
- [`magenta`](magenta.md)
- [`red`](red.md)
- [`white`](white.md)
- [`yellow`](yellow.md)
