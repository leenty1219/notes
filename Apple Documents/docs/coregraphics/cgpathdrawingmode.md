---
title: "CGPathDrawingMode"
path: /documentation/coregraphics/cgpathdrawingmode
url: https://developer.apple.com/documentation/coregraphics/cgpathdrawingmode
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathDrawingMode

*Enumeration*

Options for rendering a path.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGPathDrawingMode
```

## Overview

You can pass a path drawing mode constant to the function [`drawPath(using:)`](cgcontext/drawpath(using_)~57146a.md) to specify how Core Graphics should paint a graphics context’s current path.

## Topics

### Constants

- [`CGPathDrawingMode.fill`](cgpathdrawingmode/fill.md) — Render the area contained within the path using the non-zero winding number rule.
- [`CGPathDrawingMode.eoFill`](cgpathdrawingmode/eofill.md) — Render the area within the path using the even-odd rule.
- [`CGPathDrawingMode.stroke`](cgpathdrawingmode/stroke.md) — Render a line along the path.
- [`CGPathDrawingMode.fillStroke`](cgpathdrawingmode/fillstroke.md) — First fill and then stroke the path, using the nonzero winding number rule.
- [`CGPathDrawingMode.eoFillStroke`](cgpathdrawingmode/eofillstroke.md) — First fill and then stroke the path, using the even-odd rule.

### Initializers

- [`init(rawValue:)`](cgpathdrawingmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Drawing the Current Graphics Path

- [`drawPath(using:)`](cgcontext/drawpath(using_)~57146a.md) — Draws the current path using the provided drawing mode.
- [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) — Paints the area within the current path, as determined by the specified fill rule.
- [`strokePath()`](cgcontext/strokepath().md) — Paints a line along the current path.
