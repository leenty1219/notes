---
title: "removeCredentialIdentities(_:completion:)"
path: /documentation/authenticationservices/ascredentialidentitystore/removecredentialidentities(_:completion:)-2ygnf
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/removecredentialidentities(_:completion:)-2ygnf
kind: method
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# removeCredentialIdentities(_:completion:)

*Instance Method*

Removes the given credential identities from the store.

**Availability:** iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func removeCredentialIdentities(_ credentialIdentities: [ASPasswordCredentialIdentity], completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func removeCredentialIdentities(_ credentialIdentities: [ASPasswordCredentialIdentity]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `credentialIdentities`: An array of [`ASPasswordCredentialIdentity`](../aspasswordcredentialidentity.md) objects to remove from the store.
- `completion`: An optional completion handler called after removing the credential identities. If the operation fails, an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) is provided and none of the objects in `credentialIdentities` is removed from the store.

## Discussion

Use this method only if the store supports incremental updates to remove previously added credentials to the store.

## See Also

### Deprecated methods

- [`saveCredentialIdentities(_:completion:)`](savecredentialidentities(__completion_)-5vs4m~2bc8c0.md) — Saves the given credential identities to the store. *(deprecated)*
- [`replaceCredentialIdentities(with:completion:)`](replacecredentialidentities(with_completion_)~eb565b.md) — Replaces existing credential identities with new credential identities. *(deprecated)*
