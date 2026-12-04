---
title: "ASVerificationCode"
path: /documentation/authenticationservices/asverificationcode
url: https://developer.apple.com/documentation/authenticationservices/asverificationcode
kind: struct
module: Authentication Services
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# ASVerificationCode

*Structure*

This is an instance of a verification code.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct ASVerificationCode
```

## Overview

It represents a code at a specific point in time.

## Topics

### Initializers

- [`init(code:timestamp:domain:embeddedDomains:id:)`](asverificationcode/init(code_timestamp_domain_embeddeddomains_id_)~7912e7.md)

### Instance Properties

- [`code`](asverificationcode/code.md) — The system’s best understanding of the code that can be used for verification purposes.
- [`domain`](asverificationcode/domain.md) — The domain associated with the code, if one exists.
- [`embeddedDomains`](asverificationcode/embeddeddomains.md) — Embedded page or frame domains. For domain-bound codes, this array contains all the domains specified after the code field.
- [`timestamp`](asverificationcode/timestamp.md) — Date when the message was received by the device.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
