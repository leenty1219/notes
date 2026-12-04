---
title: "CTUnderlineStyle"
path: /documentation/coretext/ctunderlinestyle
url: https://developer.apple.com/documentation/coretext/ctunderlinestyle
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTUnderlineStyle

*Structure*

Underline style specifiers.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTUnderlineStyle
```

## Overview

You can apply these underline style specifiers to the value that you set with the [`kCTUnderlineStyleAttributeName`](kctunderlinestyleattributename.md) attribute. These specifiers control the underline style Core Text uses when rendering the text to which the attribute applies.

## Topics

### Constants

- [`single`](ctunderlinestyle/single.md) — A specifier that indicates to draw an underline consisting of a single line.
- [`thick`](ctunderlinestyle/thick.md) — A specifier that indicates to draw an underline consisting of a thick line.
- [`double`](ctunderlinestyle/double.md) — A specifier that indicates to draw an underline consisting of a double line.

### Initializers

- [`init(rawValue:)`](ctunderlinestyle/init(rawvalue_)~856649.md) — Creates an underline style structure with the specified raw value.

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

### Constants

- [String Attribute Name Constants](string-attribute-name-constants.md) — These constants represent string attribute names.
- [`CTUnderlineStyleModifiers`](ctunderlinestylemodifiers.md) — Underline style modifiers.
