---
title: "CFCharacterSetPredefinedSet"
path: /documentation/corefoundation/cfcharactersetpredefinedset
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetpredefinedset
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetPredefinedSet

*Enumeration*

Defines a predefined character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFCharacterSetPredefinedSet
```

## Overview

See [Predefined CFCharacterSet Selector Values](predefined_cfcharacterset_selector_values.md) for values.

## Topics

### Enumeration Cases

- [`CFCharacterSetPredefinedSet.alphaNumeric`](cfcharactersetpredefinedset/alphanumeric.md) — Alpha Numeric character set (Unicode General Category L*, M*, & N*).
- [`CFCharacterSetPredefinedSet.capitalizedLetter`](cfcharactersetpredefinedset/capitalizedletter.md) — Titlecase character set (Unicode General Category Lt).
- [`CFCharacterSetPredefinedSet.control`](cfcharactersetpredefinedset/control.md) — Control character set (Unicode General Category Cc and Cf).
- [`CFCharacterSetPredefinedSet.decimalDigit`](cfcharactersetpredefinedset/decimaldigit.md) — Decimal digit character set.
- [`CFCharacterSetPredefinedSet.decomposable`](cfcharactersetpredefinedset/decomposable.md) — Canonically decomposable character set.
- [`CFCharacterSetPredefinedSet.illegal`](cfcharactersetpredefinedset/illegal.md) — Illegal character set.
- [`CFCharacterSetPredefinedSet.letter`](cfcharactersetpredefinedset/letter.md) — Letter character set (Unicode General Category L* & M*).
- [`CFCharacterSetPredefinedSet.lowercaseLetter`](cfcharactersetpredefinedset/lowercaseletter.md) — Lowercase character set (Unicode General Category Ll).
- [`CFCharacterSetPredefinedSet.newline`](cfcharactersetpredefinedset/newline.md) — Newline character set (`U000A ~ U000D`, `U0085`, `U2028`, and `U2029`).
- [`CFCharacterSetPredefinedSet.nonBase`](cfcharactersetpredefinedset/nonbase.md) — Non-base character set (Unicode General Category M*).
- [`CFCharacterSetPredefinedSet.punctuation`](cfcharactersetpredefinedset/punctuation.md) — Punctuation character set (Unicode General Category P*).
- [`CFCharacterSetPredefinedSet.symbol`](cfcharactersetpredefinedset/symbol.md) — Symbol character set (Unicode General Category S*).
- [`CFCharacterSetPredefinedSet.uppercaseLetter`](cfcharactersetpredefinedset/uppercaseletter.md) — Uppercase character set (Unicode General Category Lu and Lt).
- [`CFCharacterSetPredefinedSet.whitespace`](cfcharactersetpredefinedset/whitespace.md) — Whitespace character set (Unicode General Category Zs and U0009 CHARACTER TABULATION).
- [`CFCharacterSetPredefinedSet.whitespaceAndNewline`](cfcharactersetpredefinedset/whitespaceandnewline.md) — Whitespace and Newline character set (Unicode General Category Z*, `U000A ~ U000D`, and `U0085`).

### Initializers

- [`init(rawValue:)`](cfcharactersetpredefinedset/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
