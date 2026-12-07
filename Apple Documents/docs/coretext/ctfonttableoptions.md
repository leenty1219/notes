---
title: "CTFontTableOptions"
path: /documentation/coretext/ctfonttableoptions
url: https://developer.apple.com/documentation/coretext/ctfonttableoptions
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontTableOptions

*Structure*

Constants that describe font table options.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTFontTableOptions
```

## Topics

### Constants

- [`init(rawValue:)`](ctfonttableoptions/init(rawvalue_)~856649.md) — Creates a font table options structure with the specified raw value.
- [`excludeSynthetic`](ctfonttableoptions/excludesynthetic.md) — The font table excludes synthetic font data. *(deprecated)*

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

- [`CTFontUIFontType`](ctfontuifonttype.md) — Constants that represent the specific user-interface purpose to specify for font creation.
- [`CTFontTableTag`](ctfonttabletag.md) — Font table tags provide access to font table data.
- [`CTFontOptions`](ctfontoptions.md) — Options for font creation and descriptor matching.
