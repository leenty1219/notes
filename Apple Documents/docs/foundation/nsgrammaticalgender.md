---
title: "NSGrammaticalGender"
path: /documentation/foundation/nsgrammaticalgender
url: https://developer.apple.com/documentation/foundation/nsgrammaticalgender
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSGrammaticalGender

*Enumeration*

A representation of grammatical gender, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum NSGrammaticalGender
```

## Topics

### Determining Grammatical Gender

- [`NSGrammaticalGender.feminine`](nsgrammaticalgender/feminine.md) — The feminine grammatical gender.
- [`NSGrammaticalGender.masculine`](nsgrammaticalgender/masculine.md) — The masculine grammatical gender.
- [`NSGrammaticalGender.neuter`](nsgrammaticalgender/neuter.md) — A value to not specify gender when inflecting a string.
- [`NSGrammaticalGender.notSet`](nsgrammaticalgender/notset.md) — A value that indicates the gender is unset.

### Initializers

- [`init(rawValue:)`](nsgrammaticalgender/init(rawvalue_)~856649.md)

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

- [`NSGrammaticalNumber`](nsgrammaticalnumber.md) — A representation of grammatical number, used for inflecting strings.
- [`NSGrammaticalPartOfSpeech`](nsgrammaticalpartofspeech.md) — A representation of grammatical parts of speech, used for inflecting strings.
