---
title: "ColorMatrix"
path: /documentation/swiftui/colormatrix
url: https://developer.apple.com/documentation/swiftui/colormatrix
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ColorMatrix

*Structure*

A matrix to use in an RGBA color transformation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct ColorMatrix
```

## Overview

The matrix has five columns, each with a red, green, blue, and alpha component. You can use the matrix for tasks like creating a color transformation [`GraphicsContext.Filter`](graphicscontext/filter.md) for a [`GraphicsContext`](graphicscontext.md) using the [`colorMatrix(_:)`](graphicscontext/filter/colormatrix(__)~b4a13a.md) method.

## Topics

### Creating an identity matrix

- [`init()`](colormatrix/init().md) — Creates the identity matrix.

### First column

- [`r1`](colormatrix/r1.md)
- [`g1`](colormatrix/g1.md)
- [`b1`](colormatrix/b1.md)
- [`a1`](colormatrix/a1.md)

### Second column

- [`r2`](colormatrix/r2.md)
- [`g2`](colormatrix/g2.md)
- [`b2`](colormatrix/b2.md)
- [`a2`](colormatrix/a2.md)

### Third column

- [`r3`](colormatrix/r3.md)
- [`g3`](colormatrix/g3.md)
- [`b3`](colormatrix/b3.md)
- [`a3`](colormatrix/a3.md)

### Fourth column

- [`r4`](colormatrix/r4.md)
- [`g4`](colormatrix/g4.md)
- [`b4`](colormatrix/b4.md)
- [`a4`](colormatrix/a4.md)

### Fifth column

- [`r5`](colormatrix/r5.md)
- [`g5`](colormatrix/g5.md)
- [`b5`](colormatrix/b5.md)
- [`a5`](colormatrix/a5.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying blur and shadows

- [`blur(radius:opaque:)`](view/blur(radius_opaque_)~fd7041.md) — Applies a Gaussian blur to this view.
- [`shadow(color:radius:x:y:)`](view/shadow(color_radius_x_y_)~36b3d9.md) — Adds a shadow to this view.
