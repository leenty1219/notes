---
title: "CTFontOptions"
path: /documentation/coretext/ctfontoptions
url: https://developer.apple.com/documentation/coretext/ctfontoptions
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontOptions

*Structure*

Options for font creation and descriptor matching.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTFontOptions
```

## Overview

Use these options with the functions [`CTFontCreateWithNameAndOptions(_:_:_:_:)`](ctfontcreatewithnameandoptions(________)~6938b8.md) and [`CTFontCreateWithFontDescriptorAndOptions(_:_:_:_:)`](ctfontcreatewithfontdescriptorandoptions(________)~6816b0.md).

## Topics

### Constants

- [`preventAutoActivation`](ctfontoptions/preventautoactivation.md) — Prevents automatic font activation.
- [`preferSystemFont`](ctfontoptions/prefersystemfont.md) — Font matching prefers to match Apple system fonts.

### Initializers

- [`init(rawValue:)`](ctfontoptions/init(rawvalue_)~856649.md) — Creates a font options structure with the specified raw value.

### Type Properties

- [`preventAutoDownload`](ctfontoptions/preventautodownload.md)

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
- [`CTFontTableOptions`](ctfonttableoptions.md) — Constants that describe font table options.
