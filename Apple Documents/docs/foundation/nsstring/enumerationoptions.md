---
title: "NSString.EnumerationOptions"
path: /documentation/foundation/nsstring/enumerationoptions
url: https://developer.apple.com/documentation/foundation/nsstring/enumerationoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSString.EnumerationOptions

*Structure*

Constants to specify kinds of substrings and styles of enumeration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct EnumerationOptions
```

## Overview

These options are used with the [`enumerateSubstrings(in:options:using:)`](enumeratesubstrings(in_options_using_)~bd4dda.md) method. Pass in one `NSStringEnumerationBy...` option and combine with any of the remaining enumeration style constants using the C bitwise `OR` operator.

## Topics

### Constants

- [`byLines`](enumerationoptions/bylines.md)
- [`byParagraphs`](enumerationoptions/byparagraphs.md)
- [`byComposedCharacterSequences`](enumerationoptions/bycomposedcharactersequences.md)
- [`byWords`](enumerationoptions/bywords.md)
- [`bySentences`](enumerationoptions/bysentences.md)
- [`reverse`](enumerationoptions/reverse.md)
- [`substringNotRequired`](enumerationoptions/substringnotrequired.md)
- [`localized`](enumerationoptions/localized.md)

### Initializers

- [`init(_:)`](enumerationoptions/init(__)~00a2b9.md)
- [`init(rawValue:)`](enumerationoptions/init(rawvalue_)~856649.md)

### Instance Methods

- [`contains(_:)`](enumerationoptions/contains(__)~6f3567.md)
- [`formIntersection(_:)`](enumerationoptions/formintersection(__)~55c8a2.md)
- [`formSymmetricDifference(_:)`](enumerationoptions/formsymmetricdifference(__)~30d3a2.md)
- [`formUnion(_:)`](enumerationoptions/formunion(__)~9e2b1c.md)
- [`insert(_:)`](enumerationoptions/insert(__)~85d6ba.md)
- [`isSubset(of:)`](enumerationoptions/issubset(of_)~fd5a80.md)
- [`remove(_:)`](enumerationoptions/remove(__)~429b14.md)

### Type Properties

- [`byCaretPositions`](enumerationoptions/bycaretpositions.md)
- [`byDeletionClusters`](enumerationoptions/bydeletionclusters.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Performing Linguistic Analysis

- [`enumerateLinguisticTags(in:scheme:options:orthography:using:)`](enumeratelinguistictags(in_scheme_options_orthography_using_)~7904f7.md) — Performs linguistic analysis on the specified string by enumerating the specific range of the string, providing the Block with the located tags. *(deprecated)*
- [`linguisticTags(in:scheme:options:orthography:tokenRanges:)`](linguistictags(in_scheme_options_orthography_tokenranges_)~640374.md) — Returns an array of linguistic tags for the specified range and requested tags within the receiving string. *(deprecated)*
