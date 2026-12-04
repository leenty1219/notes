---
title: "replaceCredentialIdentities(with:completion:)"
path: /documentation/authenticationservices/ascredentialidentitystore/replacecredentialidentities(with:completion:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/replacecredentialidentities(with:completion:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# replaceCredentialIdentities(with:completion:)

*Instance Method*

Replaces existing credential identities with new credential identities.

**Availability:** iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func replaceCredentialIdentities(with newCredentialIdentities: [ASPasswordCredentialIdentity], completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func replaceCredentialIdentities(with newCredentialIdentities: [ASPasswordCredentialIdentity]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `newCredentialIdentities`: An array of new credential identity objects to replace the old ones.
- `completion`: An optional completion block called after the operation finishes.

## Discussion

This method deletes existing credential identities that are persisted in the store and saves the newly provided credential identity objects. If the operation fails, an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) is provided and none of the new credential identities are saved.

## See Also

### Deprecated methods

- [`saveCredentialIdentities(_:completion:)`](savecredentialidentities(__completion_)-5vs4m~2bc8c0.md) — Saves the given credential identities to the store. *(deprecated)*
- [`removeCredentialIdentities(_:completion:)`](removecredentialidentities(__completion_)-2ygnf~de6cfb.md) — Removes the given credential identities from the store. *(deprecated)*
