---
title: "Font"
path: /documentation/swiftui/font
url: https://developer.apple.com/documentation/swiftui/font
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Font

*Structure*

An environment-dependent font.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Font
```

## Overview

The system resolves a font’s value at the time it uses the font in a given environment because [`Font`](font.md) is a late-binding token.

## Topics

### Getting standard fonts

- [`extraLargeTitle2`](font/extralargetitle2.md) — Create a font with the second level extra large title text style.
- [`extraLargeTitle`](font/extralargetitle.md) — Create a font with the extra large title text style.
- [`largeTitle`](font/largetitle.md) — A font with the large title text style.
- [`title`](font/title.md) — A font with the title text style.
- [`title2`](font/title2.md) — Create a font for second level hierarchical headings.
- [`title3`](font/title3.md) — Create a font for third level hierarchical headings.
- [`headline`](font/headline.md) — A font with the headline text style.
- [`subheadline`](font/subheadline.md) — A font with the subheadline text style.
- [`body`](font/body.md) — A font with the body text style.
- [`callout`](font/callout.md) — A font with the callout text style.
- [`caption`](font/caption.md) — A font with the caption text style.
- [`caption2`](font/caption2.md) — Create a font with the alternate caption text style.
- [`footnote`](font/footnote.md) — A font with the footnote text style.

### Getting system fonts

- [`system(_:design:weight:)`](font/system(__design_weight_)~ec2894.md) — Gets a system font that uses the specified style, design, and weight.
- [`Font.Design`](font/design.md) — A design to use for fonts.
- [`Font.TextStyle`](font/textstyle.md) — A dynamic text style to use for fonts.
- [`Font.Weight`](font/weight.md) — A weight to use for fonts.
- [`system(size:weight:design:)`](font/system(size_weight_design_)-697b2~3d58e8.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text.
- [`system(_:design:)`](font/system(__design_)~9c4423.md) — Gets a system font with the given text style and design. *(deprecated)*
- [`system(size:weight:design:)`](font/system(size_weight_design_)-73a88~c9d169.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text. *(deprecated)*

### Creating custom fonts

- [`custom(_:fixedSize:)`](font/custom(__fixedsize_)~44a3f9.md) — Create a custom font with the given `name` and a fixed `size` that does not scale with Dynamic Type.
- [`custom(_:size:relativeTo:)`](font/custom(__size_relativeto_)~8e8389.md) — Create a custom font with the given `name` and `size` that scales relative to the given `textStyle`.
- [`custom(_:size:)`](font/custom(__size_)~bad5e5.md) — Create a custom font with the given `name` and `size` that scales with the body text style.

### Getting a font from another font

- [`init(_:)`](font/init(__)~00a2b9.md) — Creates a custom font from a platform font instance.

### Styling a font

- [`bold()`](font/bold().md) — Adds bold or emphasized styling to the font.
- [`italic()`](font/italic().md) — Adds italics to the font.
- [`monospaced()`](font/monospaced().md) — Returns a fixed-width font from the same family as the base font.
- [`monospacedDigit()`](font/monospaceddigit().md) — Returns a modified font that uses fixed-width digits, while leaving other characters proportionally spaced.
- [`smallCaps()`](font/smallcaps().md) — Adjusts the font to enable all small capitals.
- [`lowercaseSmallCaps()`](font/lowercasesmallcaps().md) — Adjusts the font to enable lowercase small capitals.
- [`uppercaseSmallCaps()`](font/uppercasesmallcaps().md) — Adjusts the font to enable uppercase small capitals.
- [`weight(_:)`](font/weight(__)~3113ff.md) — Sets the weight of the font.
- [`width(_:)`](font/width(__)~56c989.md) — Sets the width of the font.
- [`Font.Width`](font/width.md) — A width to use for fonts that have multiple widths.
- [`leading(_:)`](font/leading(__)~32fc7a.md) — Adjusts the line spacing of a font.
- [`Font.Leading`](font/leading.md) — A line spacing adjustment that you can apply to a font.

### Structures

- [`Font.Context`](font/context.md) — Information used to resolve a font.
- [`Font.Resolved`](font/resolved.md) — A concrete font value.

### Instance Methods

- [`bold(_:)`](font/bold(__)~c0bb89.md) — Adds or removes bold or emphasized styling on the font.
- [`italic(_:)`](font/italic(__)~d310d7.md) — Adds/removes italics on the font.
- [`lowercaseSmallCaps(_:)`](font/lowercasesmallcaps(__)~7bee07.md) — Adjusts the font to enable/disable lowercase small capitals.
- [`monospaced(_:)`](font/monospaced(__)~7813ed.md) — Returns a font adding or removing fixed-width design from the same family as the base font.
- [`pointSize(_:)`](font/pointsize(__)~74ec89.md) — Sets the point size of the font explicitly.
- [`resolve(in:)`](font/resolve(in_)~f7939e.md) — Evaluates this font to a resolved font given the current context.
- [`scaled(by:)`](font/scaled(by_)~12f740.md) — Scales the point size of the font.
- [`smallCaps(_:)`](font/smallcaps(__)~35d7a0.md) — Adjusts the font to enable/disable all small capitals.
- [`uppercaseSmallCaps(_:)`](font/uppercasesmallcaps(__)~e9083f.md) — Adjusts the font to enable/disable uppercase small capitals.

### Type Properties

- [`default`](font/default.md) — The effective SwiftUI font used in any given environment.

### Type Methods

- [`system(size:weight:design:)`](font/system(size_weight_design_)~f5b509.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting a font

- [Applying custom fonts to text](applying-custom-fonts-to-text.md) — Add and use a font in your app that scales with Dynamic Type.
- [`font(_:)`](view/font(__)~d141ae.md) — Sets the default font for text in this view.
- [`fontDesign(_:)`](view/fontdesign(__)~691f2d.md) — Sets the font design of the text in this view.
- [`fontWeight(_:)`](view/fontweight(__)~8815e6.md) — Sets the font weight of the text in this view.
- [`fontWidth(_:)`](view/fontwidth(__)~3b14ec.md) — Sets the font width of the text in this view.
- [`font`](environmentvalues/font.md) — The default font of this environment.
