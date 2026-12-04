---
title: "NSTextCheckingResult.CheckingType"
path: /documentation/foundation/nstextcheckingresult/checkingtype
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/checkingtype
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSTextCheckingResult.CheckingType

*Structure*

These constants specify the type of checking the methods should do. They are returned by [`resultType`](resulttype.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CheckingType
```

## Topics

### Constants

- [`orthography`](checkingtype/orthography.md) — Attempts to identify the language
- [`spelling`](checkingtype/spelling.md) — Checks spelling.
- [`grammar`](checkingtype/grammar.md) — Checks grammar.
- [`date`](checkingtype/date.md) — Attempts to locate dates.
- [`address`](checkingtype/address.md) — Attempts to locate addresses.
- [`link`](checkingtype/link.md) — Attempts to locate URL links.
- [`quote`](checkingtype/quote.md) — Replaces quotes with smart quotes.
- [`dash`](checkingtype/dash.md) — Replaces dashes with em-dashes.
- [`replacement`](checkingtype/replacement.md) — Replaces characters such as (c) with the appropriate symbol (in this case ©).
- [`correction`](checkingtype/correction.md) — Performs autocorrection on misspelled words.
- [`regularExpression`](checkingtype/regularexpression.md) — Matches a regular expression.
- [`phoneNumber`](checkingtype/phonenumber.md) — Matches a phone number.
- [`transitInformation`](checkingtype/transitinformation.md) — Matches a transit information, for example, flight information.

### Initializers

- [`init(rawValue:)`](checkingtype/init(rawvalue_)~856649.md)

### Type Properties

- [`allCustomTypes`](checkingtype/allcustomtypes.md)
- [`allSystemTypes`](checkingtype/allsystemtypes.md)
- [`allTypes`](checkingtype/alltypes.md)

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

### Constants

- [Keys for Transit Components](../keys-for-transit-components.md) — The following constants identify the possible keys returned in the components dictionary.
- [Keys for Address Components](../keys-for-address-components.md) — The following constants identify the possible keys returned in the [`addressComponents`](addresscomponents.md) dictionary.
- [`NSTextCheckingTypes`](../nstextcheckingtypes.md) — Defines the types of checking that are available. These values can be combined using the C-bitwise OR operator. The system supports its own internal types, and the user can extend those types by subclassing `NSTextCheckingResult` and add...
- [`NSTextCheckingKey`](../nstextcheckingkey.md)
- [Anonymous](../1476845-anonymous.md)
