---
title: "LAAccessControlOperation"
path: /documentation/localauthentication/laaccesscontroloperation
url: https://developer.apple.com/documentation/localauthentication/laaccesscontroloperation
kind: enum
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+"
---

# LAAccessControlOperation

*Enumeration*

Operations to be evaluated for access control.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+

```swift
enum LAAccessControlOperation
```

## Overview

Use one of these values to specify the operation for which you want to evaluate an access control when calling the [`evaluateAccessControl(_:operation:localizedReason:reply:)`](lacontext/evaluateaccesscontrol(__operation_localizedreason_reply_)~17dcde.md) method.

## Topics

### Constants

- [`LAAccessControlOperation.createItem`](laaccesscontroloperation/createitem.md) — Specifies that access control is used for item creation.
- [`LAAccessControlOperation.useItem`](laaccesscontroloperation/useitem.md) — Specifies that access control is used for accessing an existing item.
- [`LAAccessControlOperation.createKey`](laaccesscontroloperation/createkey.md) — Specifies that access control is used for key creation.
- [`LAAccessControlOperation.useKeySign`](laaccesscontroloperation/usekeysign.md) — Specifies that access control is used for accessing an existing key.
- [`LAAccessControlOperation.useKeyDecrypt`](laaccesscontroloperation/usekeydecrypt.md) — Specifies that access control is used for data decryption using existing key.
- [`LAAccessControlOperation.useKeyKeyExchange`](laaccesscontroloperation/usekeykeyexchange.md) — Specifies that access control is used for key exchange.

### Initializers

- [`init(rawValue:)`](laaccesscontroloperation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Evaluating access controls

- [`evaluateAccessControl(_:operation:localizedReason:reply:)`](lacontext/evaluateaccesscontrol(__operation_localizedreason_reply_)~17dcde.md) — Evaluates an access control for a given operation.
- [`interactionNotAllowed`](lacontext/interactionnotallowed.md) — A Boolean value indicating whether authentication can be interactive.
