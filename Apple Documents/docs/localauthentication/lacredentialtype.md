---
title: "LACredentialType"
path: /documentation/localauthentication/lacredentialtype
url: https://developer.apple.com/documentation/localauthentication/lacredentialtype
kind: enum
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+"
---

# LACredentialType

*Enumeration*

The types of credentials to be used for authentication.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+

```swift
enum LACredentialType
```

## Topics

### Cases

- [`LACredentialType.applicationPassword`](lacredentialtype/applicationpassword.md) — Specifies that a password is provided by the application.
- [`LACredentialType.smartCardPIN`](lacredentialtype/smartcardpin.md)

### Constants

- [`kLACredentialTypeApplicationPassword`](klacredentialtypeapplicationpassword.md) — Specifies that a password is provided by the application.
- [`kLACredentialSmartCardPIN`](klacredentialsmartcardpin.md)

### Initializers

- [`init(rawValue:)`](lacredentialtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing credentials

- [`setCredential(_:type:)`](lacontext/setcredential(__type_)~aac08c.md) — Sets an application-provided credential to be used when evaluating authentication.
- [`isCredentialSet(_:)`](lacontext/iscredentialset(__)~820a91.md) — Returns a Boolean value indicating whether the specified credential type is set.
