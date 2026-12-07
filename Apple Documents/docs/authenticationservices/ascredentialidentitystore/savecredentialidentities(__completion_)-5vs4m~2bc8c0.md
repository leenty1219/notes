---
title: "saveCredentialIdentities(_:completion:)"
path: /documentation/authenticationservices/ascredentialidentitystore/savecredentialidentities(_:completion:)-5vs4m
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/savecredentialidentities(_:completion:)-5vs4m
kind: method
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# saveCredentialIdentities(_:completion:)

*Instance Method*

Saves the given credential identities to the store.

**Availability:** iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func saveCredentialIdentities(_ credentialIdentities: [ASPasswordCredentialIdentity], completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func saveCredentialIdentities(_ credentialIdentities: [ASPasswordCredentialIdentity]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `credentialIdentities`: An array of [`ASPasswordCredentialIdentity`](../aspasswordcredentialidentity.md) objects to save to the store.
- `completion`: An optional completion handler to be called after adding the credential identities. If the operation fails, an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) will be provided and none of the objects in credentialIdentities are saved to the store.

## Discussion

If the store supports incremental updates, call this method to add new credential identities since the last time the store was updated. Otherwise, call this method to pass all credential identities. If some credential identities in `credentialIdentities` already exist in the store, they will be replaced by those from `credentialIdentities`.

## See Also

### Deprecated methods

- [`replaceCredentialIdentities(with:completion:)`](replacecredentialidentities(with_completion_)~eb565b.md) — Replaces existing credential identities with new credential identities. *(deprecated)*
- [`removeCredentialIdentities(_:completion:)`](removecredentialidentities(__completion_)-2ygnf~de6cfb.md) — Removes the given credential identities from the store. *(deprecated)*
