---
title: "Gradient.ColorSpace"
path: /documentation/swiftui/gradient/colorspace
url: https://developer.apple.com/documentation/swiftui/gradient/colorspace
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Gradient.ColorSpace

*Structure*

A method of interpolating between the colors in a gradient.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct ColorSpace
```

## Topics

### Getting an interpolation method

- [`device`](colorspace/device.md) — Interpolates gradient colors in the output color space.
- [`perceptual`](colorspace/perceptual.md) — Interpolates gradient colors in a perceptual color space.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with color spaces

- [`colorSpace(_:)`](colorspace(__)~70b69f.md) — Returns a version of the gradient that will use a specified color space for interpolating between its colors.
