---
title: "CTRubyOverhang"
path: /documentation/coretext/ctrubyoverhang
url: https://developer.apple.com/documentation/coretext/ctrubyoverhang
kind: enum
module: Core Text
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRubyOverhang

*Enumeration*

Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CTRubyOverhang
```

## Topics

### Constants

- [`CTRubyOverhang.auto`](ctrubyoverhang/auto.md) — The ruby text can overhang adjacent text on both sides.
- [`CTRubyOverhang.start`](ctrubyoverhang/start.md) — The ruby text can overhang the text that precedes it.
- [`CTRubyOverhang.end`](ctrubyoverhang/end.md) — The ruby text can overhang the text that follows it.
- [`CTRubyOverhang.none`](ctrubyoverhang/none.md) — The ruby text can’t overhang the preceding or following text.
- [`CTRubyOverhang.invalid`](ctrubyoverhang/invalid.md) — The overhang specification is invalid.

### Initializers

- [`init(rawValue:)`](ctrubyoverhang/init(rawvalue_)~856649.md)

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
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
