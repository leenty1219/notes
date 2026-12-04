---
title: "CGColorRenderingIntent"
path: /documentation/coregraphics/cgcolorrenderingintent
url: https://developer.apple.com/documentation/coregraphics/cgcolorrenderingintent
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColorRenderingIntent

*Enumeration*

Handling options for colors that are not located within the destination color space of a graphics context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGColorRenderingIntent
```

## Overview

The rendering intent specifies how Quartz should handle colors that are not located within the gamut of the destination color space of a graphics context. It determines the exact method used to map colors from one color space to another. If you do not explicitly set the rendering intent by calling the function [`setRenderingIntent(_:)`](cgcontext/setrenderingintent(__)~33c1b0.md), the graphics context uses the relative colorimetric rendering intent, except when drawing sampled images.

## Topics

### Constants

- [`CGColorRenderingIntent.defaultIntent`](cgcolorrenderingintent/defaultintent.md) — The default rendering intent for the graphics context.
- [`CGColorRenderingIntent.absoluteColorimetric`](cgcolorrenderingintent/absolutecolorimetric.md)
- [`CGColorRenderingIntent.relativeColorimetric`](cgcolorrenderingintent/relativecolorimetric.md)
- [`CGColorRenderingIntent.perceptual`](cgcolorrenderingintent/perceptual.md) — Preserve the visual relationship between colors by compressing the gamut of the graphics context to fit inside the gamut of the output device. Perceptual intent is good for photographs and other complex, detailed images.
- [`CGColorRenderingIntent.saturation`](cgcolorrenderingintent/saturation.md)

### Initializers

- [`init(rawValue:)`](cgcolorrenderingintent/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
