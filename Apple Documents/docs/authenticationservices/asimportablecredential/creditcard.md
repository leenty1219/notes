---
title: "ASImportableCredential.CreditCard"
path: /documentation/authenticationservices/asimportablecredential/creditcard
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/creditcard
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.CreditCard

*Structure*

A type to represent credit card information.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct CreditCard
```

## Overview

This type is a representation of `CreditCard` as defined in the Credential Exchange Format (CXF) specification.

## Topics

### Accessing credit card properties

- [`number`](creditcard/number.md) — The card number.
- [`fullName`](creditcard/fullname.md) — The full name of the card owner.
- [`cardType`](creditcard/cardtype.md) — The card type, if any.
- [`verificationNumber`](creditcard/verificationnumber.md) — The verification number, such as the CVC code.
- [`expiryDate`](creditcard/expirydate.md) — The expiration date, if any, in MM/DD format.
- [`validFrom`](creditcard/validfrom.md) — The date from which the card is valid, if any.

### Initializers

- [`init(number:fullName:cardType:verificationNumber:pin:expiryDate:validFrom:)`](creditcard/init(number_fullname_cardtype_verificationnumber_pin_expirydate_validfrom_)~f4b52a.md)

### Instance Properties

- [`pin`](creditcard/pin.md) — Optional: The PIN number.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identity credential types

- [`ASImportableCredential.creditCard(_:)`](creditcard(__)~3728b1.md) — A credit card credential.
