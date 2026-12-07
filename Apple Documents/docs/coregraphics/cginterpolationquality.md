---
title: "CGInterpolationQuality"
path: /documentation/coregraphics/cginterpolationquality
url: https://developer.apple.com/documentation/coregraphics/cginterpolationquality
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGInterpolationQuality

*Enumeration*

Levels of interpolation quality for rendering an image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGInterpolationQuality
```

## Overview

You use the function [`CGContextSetInterpolationQuality`](cgcontextsetinterpolationquality.md) to set the interpolation quality in a graphics context.

## Topics

### Constants

- [`CGInterpolationQuality.default`](cginterpolationquality/default.md) — The default level of quality.
- [`CGInterpolationQuality.none`](cginterpolationquality/none.md) — No interpolation.
- [`CGInterpolationQuality.low`](cginterpolationquality/low.md) — A low level of interpolation quality. This setting may speed up image rendering.
- [`CGInterpolationQuality.medium`](cginterpolationquality/medium.md) — A medium level of interpolation quality. This setting is slower than the low setting but faster than the high setting.
- [`CGInterpolationQuality.high`](cginterpolationquality/high.md) — A high level of interpolation quality. This setting may slow down image rendering.

### Initializers

- [`init(rawValue:)`](cginterpolationquality/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Drawing Images and PDF Content

- [`draw(_:in:byTiling:)`](cgcontext/draw(__in_bytiling_)~7e6be9.md) — Draws an image in the specified area.
- [`drawPDFPage(_:)`](cgcontext/drawpdfpage(__)~3df88b.md) — Draws the content of a PDF page into the current graphics context.
- [`interpolationQuality`](cgcontext/interpolationquality.md) — Returns the current level of interpolation quality for a graphics context.
