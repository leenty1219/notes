---
title: "URLCredential.Persistence"
path: /documentation/foundation/urlcredential/persistence-swift.enum
url: https://developer.apple.com/documentation/foundation/urlcredential/persistence-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCredential.Persistence

*Enumeration*

Constants that specify how long the credential will be kept.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Persistence
```

## Overview

In iOS, credentials are stored in the app’s keychain, and can be accessed only by that app (and other apps in the same keychain access group, where applicable).

In macOS, credentials are stored in the user’s keychain. The credential’s initial access control list (ACL) allows access only by that app. However, other apps can see that a password exists for a given host, port, and realm combination, and can request that the user grant permission to use that credential.

## Topics

### Persistence strategies

- [`URLCredential.Persistence.none`](persistence-swift.enum/none.md) — The credential should not be stored.
- [`URLCredential.Persistence.forSession`](persistence-swift.enum/forsession.md) — The credential should be stored only for this session.
- [`URLCredential.Persistence.permanent`](persistence-swift.enum/permanent.md) — The credential should be stored in the keychain.
- [`URLCredential.Persistence.synchronizable`](persistence-swift.enum/synchronizable.md) — The credential should be stored permanently in the keychain, and in addition should be distributed to other devices based on the owning Apple ID.

### Initializers

- [`init(rawValue:)`](persistence-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a credential

- [`init(forTrust:)`](init(fortrust_)~aeafaa.md) — Creates a URL credential instance for server trust authentication with a given accepted trust.
- [`init(identity:certificates:persistence:)`](init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(trust:)`](init(trust_)~6a3ebc.md) — Creates a URL credential instance for server trust authentication, initialized with a accepted trust.
- [`init(user:password:persistence:)`](init(user_password_persistence_)~6a51e6.md) — Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.
