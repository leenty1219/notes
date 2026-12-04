---
title: "NSGrammaticalNumber"
path: /documentation/foundation/nsgrammaticalnumber
url: https://developer.apple.com/documentation/foundation/nsgrammaticalnumber
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSGrammaticalNumber

*Enumeration*

A representation of grammatical number, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum NSGrammaticalNumber
```

## Topics

### Determining Grammatical Number

- [`NSGrammaticalNumber.zero`](nsgrammaticalnumber/zero.md) — Zero persons or things, as used for a grammatical number.
- [`NSGrammaticalNumber.singular`](nsgrammaticalnumber/singular.md) — A single person or thing, as used for a grammatical number.
- [`NSGrammaticalNumber.plural`](nsgrammaticalnumber/plural.md) — Multiple persons or things, as used for a grammatical number.
- [`NSGrammaticalNumber.pluralTwo`](nsgrammaticalnumber/pluraltwo.md) — Two persons or things, as used for a grammatical number.
- [`NSGrammaticalNumber.pluralFew`](nsgrammaticalnumber/pluralfew.md) — A small number of persons or things, as used for a grammatical number.
- [`NSGrammaticalNumber.pluralMany`](nsgrammaticalnumber/pluralmany.md) — A large number of persons or things, as used for a grammatical number.
- [`NSGrammaticalNumber.notSet`](nsgrammaticalnumber/notset.md) — A value that indicates the number is unset.

### Initializers

- [`init(rawValue:)`](nsgrammaticalnumber/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Grammatical Properties

- [`NSGrammaticalGender`](nsgrammaticalgender.md) — A representation of grammatical gender, used for inflecting strings.
- [`NSGrammaticalPartOfSpeech`](nsgrammaticalpartofspeech.md) — A representation of grammatical parts of speech, used for inflecting strings.
