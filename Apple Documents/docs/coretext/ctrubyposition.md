---
title: "CTRubyPosition"
path: /documentation/coretext/ctrubyposition
url: https://developer.apple.com/documentation/coretext/ctrubyposition
kind: enum
module: Core Text
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRubyPosition

*Enumeration*

Constants that specify the position of the ruby text relative to to the base text.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CTRubyPosition
```

## Topics

### Constants

- [`CTRubyPosition.before`](ctrubyposition/before.md) — The ruby text is positioned before the base text, appearing above horizontal text and to the right of vertical text.
- [`CTRubyPosition.after`](ctrubyposition/after.md) — The ruby text is positioned after the base text, appearing below horizontal text and to the left of vertical text.
- [`CTRubyPosition.interCharacter`](ctrubyposition/intercharacter.md) — The ruby text is positioned to the right of the base text, regardless of whether it’s horizontal or vertical.
- [`CTRubyPosition.inline`](ctrubyposition/inline.md) — The ruby text follows the base text with no special styling.
- [`CTRubyPosition.count`](ctrubyposition/count.md) — A constant that accounts for all ruby positions during ruby annotation creation.

### Initializers

- [`init(rawValue:)`](ctrubyposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CTFontDescriptorMatchingState`](ctfontdescriptormatchingstate.md) — Constants that track the progress of font descriptor matching.
- [`CTFontManagerAutoActivationSetting`](ctfontmanagerautoactivationsetting.md) — Sets the auto-activation for the specified bundle identifier.
- [`CTFontManagerError`](ctfontmanagererror.md) — Errors that prevent unregistration of fonts for a specified font file URL.
- [`CTFontManagerScope`](ctfontmanagerscope.md) — Constants that define the scope for font registration.
- [`CTLineBoundsOptions`](ctlineboundsoptions.md) — Options for getting the bounds of a line of text.
- [`CTRubyAlignment`](ctrubyalignment.md) — Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
