---
title: "CTRubyAlignment"
path: /documentation/coretext/ctrubyalignment
url: https://developer.apple.com/documentation/coretext/ctrubyalignment
kind: enum
module: Core Text
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRubyAlignment

*Enumeration*

Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CTRubyAlignment
```

## Topics

### Constants

- [`CTRubyAlignment.auto`](ctrubyalignment/auto.md) — Core Text automatically determines the alignment.
- [`CTRubyAlignment.start`](ctrubyalignment/start.md) — Aligns the ruby text with the starting edge of the base text.
- [`CTRubyAlignment.center`](ctrubyalignment/center.md) — Centers the ruby text within the width of the base text.
- [`CTRubyAlignment.end`](ctrubyalignment/end.md) — Aligns the ruby text with the ending edge of the base text.
- [`CTRubyAlignment.distributeLetter`](ctrubyalignment/distributeletter.md) — Distributes the ruby text evenly over the width of the base text, aligning the first and last characters of the ruby text with the first and last characters of the base text.
- [`CTRubyAlignment.distributeSpace`](ctrubyalignment/distributespace.md) — Distributes the ruby text evenly over the width of the base text, adding space before the first and after the last character.
- [`CTRubyAlignment.lineEdge`](ctrubyalignment/lineedge.md) — Aligns the ruby text to an adjacent line edge.
- [`CTRubyAlignment.invalid`](ctrubyalignment/invalid.md) — The alignment is invalid.

### Initializers

- [`init(rawValue:)`](ctrubyalignment/init(rawvalue_)~856649.md)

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
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
