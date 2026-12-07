---
title: "CGLineCap"
path: /documentation/coregraphics/cglinecap
url: https://developer.apple.com/documentation/coregraphics/cglinecap
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGLineCap

*Enumeration*

Styles for rendering the endpoint of a stroked line.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGLineCap
```

## Overview

A line cap specifies the method used by [`strokePath()`](cgcontext/strokepath().md) to draw the endpoint of the line. To change the line cap style in a graphics context, you use the function [`setLineCap(_:)`](cgcontext/setlinecap(__)~e555ee.md).

## Topics

### Constants

- [`CGLineCap.butt`](cglinecap/butt.md) — A line with a squared-off end. Core Graphics draws the line to extend only to the exact endpoint of the path. This is the default.
- [`CGLineCap.round`](cglinecap/round.md) — A line with a rounded end. Core Graphics draws the line to extend beyond the endpoint of the path. The line ends with a semicircular arc with a radius of 1/2 the line’s width, centered on the endpoint.
- [`CGLineCap.square`](cglinecap/square.md) — A line with a squared-off end. Core Graphics extends the line beyond the endpoint of the path for a distance equal to half the line width.

### Initializers

- [`init(rawValue:)`](cglinecap/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
