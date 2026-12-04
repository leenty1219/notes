---
title: "init(user:password:persistence:)"
path: /documentation/foundation/urlcredential/init(user:password:persistence:)
url: https://developer.apple.com/documentation/foundation/urlcredential/init(user:password:persistence:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(user:password:persistence:)

*Initializer*

Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(user: String, password: String, persistence: URLCredential.Persistence)
```

## Parameters

- `user`: The user for the credential.
- `password`: The password for `user`.
- `persistence`: A [`URLCredential.Persistence`](persistence-swift.enum.md) value indicating whether the credential should be stored permanently, for the duration of the current session, or not at all.

## Return Value

An instance of [`URLCredential`](../urlcredential.md), initialized with user name `user`, password `password`, and using persistence setting `persistence`.

## Discussion

If `persistence` is [`URLCredential.Persistence.permanent`](persistence-swift.enum/permanent.md), the credential is stored in the keychain. If `persistence` is [`URLCredential.Persistence.synchronizable`](persistence-swift.enum/synchronizable.md), it is also stored to the user’s other devices.

## See Also

### Creating a credential

- [`init(forTrust:)`](init(fortrust_)~aeafaa.md) — Creates a URL credential instance for server trust authentication with a given accepted trust.
- [`init(identity:certificates:persistence:)`](init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(trust:)`](init(trust_)~6a3ebc.md) — Creates a URL credential instance for server trust authentication, initialized with a accepted trust.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
