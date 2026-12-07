---
title: "CTLineBoundsOptions"
path: /documentation/coretext/ctlineboundsoptions
url: https://developer.apple.com/documentation/coretext/ctlineboundsoptions
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTLineBoundsOptions

*Structure*

Options for getting the bounds of a line of text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTLineBoundsOptions
```

## Overview

Passing `0` (no options) returns the typographic bounds, including typographic leading and shifts.

## Topics

### Line Bounds Options

- [`excludeTypographicLeading`](ctlineboundsoptions/excludetypographicleading.md) — An option to exclude typographic leading.
- [`excludeTypographicShifts`](ctlineboundsoptions/excludetypographicshifts.md) — An option to ignore cross-stream shifts due to positioning, such as kerning or baseline alignment.
- [`includeLanguageExtents`](ctlineboundsoptions/includelanguageextents.md) — An option to include additional space based on common glyph sequences for various languages.
- [`useGlyphPathBounds`](ctlineboundsoptions/useglyphpathbounds.md) — An option to use glyph path bounds rather than the default typographic bounds.
- [`useHangingPunctuation`](ctlineboundsoptions/usehangingpunctuation.md) — An option to enable hanging punctuation.
- [`useOpticalBounds`](ctlineboundsoptions/useopticalbounds.md) — An option to use optical bounds.

### Initializers

- [`init(rawValue:)`](ctlineboundsoptions/init(rawvalue_)~856649.md) — Creates a line bound options enumeration with the specified raw value.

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

### Enumerations

- [`CTFontDescriptorMatchingState`](ctfontdescriptormatchingstate.md) — Constants that track the progress of font descriptor matching.
- [`CTFontManagerAutoActivationSetting`](ctfontmanagerautoactivationsetting.md) — Sets the auto-activation for the specified bundle identifier.
- [`CTFontManagerError`](ctfontmanagererror.md) — Errors that prevent unregistration of fonts for a specified font file URL.
- [`CTFontManagerScope`](ctfontmanagerscope.md) — Constants that define the scope for font registration.
- [`CTRubyAlignment`](ctrubyalignment.md) — Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
