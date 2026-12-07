---
title: "CTFontSymbolicTraits"
path: /documentation/coretext/ctfontsymbolictraits
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontSymbolicTraits

*Structure*

The symbolic representation of stylistic font attributes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTFontSymbolicTraits
```

## Overview

`CTFontSymbolicTraits` symbolically describes stylistic aspects of a font. The upper 16 bits are used to describe appearance of the font, whereas the lower 16 bits are for typeface information. The font appearance information represented by the upper 16 bits can be used for stylistic font matching.

## Topics

### Initializers

- [`init(rawValue:)`](ctfontsymbolictraits/init(rawvalue_)~856649.md) — Creates a symbolic traits structure with the specified raw value.

### Symbolic Traits

- [`traitItalic`](ctfontsymbolictraits/traititalic.md) — The font typestyle is italic.
- [`traitBold`](ctfontsymbolictraits/traitbold.md) — The font typestyle is boldface.
- [`traitExpanded`](ctfontsymbolictraits/traitexpanded.md) — The font typestyle is expanded.
- [`traitCondensed`](ctfontsymbolictraits/traitcondensed.md) — The font typestyle is condensed.
- [`traitMonoSpace`](ctfontsymbolictraits/traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](ctfontsymbolictraits/traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](ctfontsymbolictraits/traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](ctfontsymbolictraits/traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](ctfontsymbolictraits/traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](ctfontsymbolictraits/traitclassmask.md) — Mask for the font class.

### Deprecated Constants

- [`italicTrait`](ctfontsymbolictraits/italictrait.md) — The font typestyle is italic. *(deprecated)*
- [`boldTrait`](ctfontsymbolictraits/boldtrait.md) — The font typestyle is boldface. *(deprecated)*
- [`expandedTrait`](ctfontsymbolictraits/expandedtrait.md) — The font typestyle is expanded. *(deprecated)*
- [`condensedTrait`](ctfontsymbolictraits/condensedtrait.md) — The font typestyle is condensed. *(deprecated)*
- [`monoSpaceTrait`](ctfontsymbolictraits/monospacetrait.md) — The font uses fixed-pitch glyphs if available. *(deprecated)*
- [`verticalTrait`](ctfontsymbolictraits/verticaltrait.md) — The font uses vertical glyph variants and metrics. *(deprecated)*
- [`uiOptimizedTrait`](ctfontsymbolictraits/uioptimizedtrait.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary. *(deprecated)*
- [`colorGlyphsTrait`](ctfontsymbolictraits/colorglyphstrait.md) — The font contains color glyphs. *(deprecated)*
- [`compositeTrait`](ctfontsymbolictraits/compositetrait.md) — The font is in Composite Font Reference format. *(deprecated)*
- [`classMaskTrait`](ctfontsymbolictraits/classmasktrait.md) — Mask for the font class. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing Font Traits

- [Font Traits](font-traits.md) — The keys for accessing font traits from a font descriptor.
- [Font Class Mask Shift Constants](font-class-mask-shift-constants.md) — These constants represent the font class mask shift.
- [`CTFontStylisticClass`](ctfontstylisticclass.md) — The stylistic class values of the font.
