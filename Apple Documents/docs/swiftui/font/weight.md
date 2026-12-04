---
title: "Font.Weight"
path: /documentation/swiftui/font/weight
url: https://developer.apple.com/documentation/swiftui/font/weight
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Font.Weight

*Structure*

A weight to use for fonts.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Weight
```

## Topics

### Getting font weights

- [`black`](weight/black.md)
- [`bold`](weight/bold.md)
- [`heavy`](weight/heavy.md)
- [`light`](weight/light.md)
- [`medium`](weight/medium.md)
- [`regular`](weight/regular.md)
- [`semibold`](weight/semibold.md)
- [`thin`](weight/thin.md)
- [`ultraLight`](weight/ultralight.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting system fonts

- [`system(_:design:weight:)`](system(__design_weight_)~ec2894.md) — Gets a system font that uses the specified style, design, and weight.
- [`Font.Design`](design.md) — A design to use for fonts.
- [`Font.TextStyle`](textstyle.md) — A dynamic text style to use for fonts.
- [`system(size:weight:design:)`](system(size_weight_design_)-697b2~3d58e8.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text.
- [`system(_:design:)`](system(__design_)~9c4423.md) — Gets a system font with the given text style and design. *(deprecated)*
- [`system(size:weight:design:)`](system(size_weight_design_)-73a88~c9d169.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text. *(deprecated)*
