---
title: "CTUnderlineStyleModifiers"
path: /documentation/coretext/ctunderlinestylemodifiers
url: https://developer.apple.com/documentation/coretext/ctunderlinestylemodifiers
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTUnderlineStyleModifiers

*Structure*

Underline style modifiers.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTUnderlineStyleModifiers
```

## Overview

You can apply these underline style modifiers to the underline style ([`CTUnderlineStyle`](ctunderlinestyle.md)) that you set with the [`kCTUnderlineStyleAttributeName`](kctunderlinestyleattributename.md) attribute. These modifiers control the pattern of the underline.

## Topics

### Constants

- [`patternSolid`](ctunderlinestylemodifiers/patternsolid.md) — A modifier that indicates to draw a solid underline.
- [`patternDot`](ctunderlinestylemodifiers/patterndot.md) — A modifier that indicates to draw an underline using a pattern of dots.
- [`patternDash`](ctunderlinestylemodifiers/patterndash.md) — A modifier that indicates to draw an underline using a pattern of dashes.
- [`patternDashDot`](ctunderlinestylemodifiers/patterndashdot.md) — A modifier that indicates to draw an underline using a pattern of alternating dashes and dots.
- [`patternDashDotDot`](ctunderlinestylemodifiers/patterndashdotdot.md) — A modifier that indicates to draw an underline using a pattern of a dash followed by two dots.

### Initializers

- [`init(rawValue:)`](ctunderlinestylemodifiers/init(rawvalue_)~856649.md) — Creates an underline style modifiers structure with the specified raw value.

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
- [`CTUnderlineStyle`](ctunderlinestyle.md) — Underline style specifiers.
