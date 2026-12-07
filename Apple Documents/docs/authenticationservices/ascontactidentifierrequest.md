---
title: "ASContactIdentifierRequest"
path: /documentation/authenticationservices/ascontactidentifierrequest
url: https://developer.apple.com/documentation/authenticationservices/ascontactidentifierrequest
kind: enum
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASContactIdentifierRequest

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum ASContactIdentifierRequest
```

## Topics

### Enumeration Cases

- [`ASContactIdentifierRequest.email`](ascontactidentifierrequest/email.md) — Indicates the app accepts an email address as the contact identifier for the new account.
- [`ASContactIdentifierRequest.phoneNumber`](ascontactidentifierrequest/phonenumber.md) — Indicates the app accepts a phone number as the contact identifier for the new account.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
