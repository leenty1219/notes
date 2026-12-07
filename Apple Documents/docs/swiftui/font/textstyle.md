---
title: "Font.TextStyle"
path: /documentation/swiftui/font/textstyle
url: https://developer.apple.com/documentation/swiftui/font/textstyle
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Font.TextStyle

*Enumeration*

A dynamic text style to use for fonts.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum TextStyle
```

## Topics

### Getting font text styles

- [`Font.TextStyle.extraLargeTitle2`](textstyle/extralargetitle2.md) — The font used for second level extra large titles.
- [`Font.TextStyle.extraLargeTitle`](textstyle/extralargetitle.md) — The font used for extra large titles.
- [`Font.TextStyle.largeTitle`](textstyle/largetitle.md) — The font style for large titles.
- [`Font.TextStyle.title`](textstyle/title.md) — The font used for first level hierarchical headings.
- [`Font.TextStyle.title2`](textstyle/title2.md) — The font used for second level hierarchical headings.
- [`Font.TextStyle.title3`](textstyle/title3.md) — The font used for third level hierarchical headings.
- [`Font.TextStyle.headline`](textstyle/headline.md) — The font used for headings.
- [`Font.TextStyle.subheadline`](textstyle/subheadline.md) — The font used for subheadings.
- [`Font.TextStyle.body`](textstyle/body.md) — The font used for body text.
- [`Font.TextStyle.callout`](textstyle/callout.md) — The font used for callouts.
- [`Font.TextStyle.caption`](textstyle/caption.md) — The font used for standard captions.
- [`Font.TextStyle.caption2`](textstyle/caption2.md) — The font used for alternate captions.
- [`Font.TextStyle.footnote`](textstyle/footnote.md) — The font used in footnotes.

## Relationships

### Conforms To

- [`CaseIterable`](../../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting system fonts

- [`system(_:design:weight:)`](system(__design_weight_)~ec2894.md) — Gets a system font that uses the specified style, design, and weight.
- [`Font.Design`](design.md) — A design to use for fonts.
- [`Font.Weight`](weight.md) — A weight to use for fonts.
- [`system(size:weight:design:)`](system(size_weight_design_)-697b2~3d58e8.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text.
- [`system(_:design:)`](system(__design_)~9c4423.md) — Gets a system font with the given text style and design. *(deprecated)*
- [`system(size:weight:design:)`](system(size_weight_design_)-73a88~c9d169.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text. *(deprecated)*
