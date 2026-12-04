---
title: "replaceCredentialIdentities(_:completion:)"
path: /documentation/authenticationservices/ascredentialidentitystore/replacecredentialidentities(_:completion:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/replacecredentialidentities(_:completion:)
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# replaceCredentialIdentities(_:completion:)

*Instance Method*

Replaces existing credential identities with new credential identities.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func replaceCredentialIdentities(_ newCredentialIdentities: [any ASCredentialIdentity], completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func replaceCredentialIdentities(_ newCredentialIdentities: [any ASCredentialIdentity]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Discussion

This method deletes existing credential identities in the store and saves the newly provided credential identity objects. On failure, this method calls the callback with an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) and doesn’t save any of the objects in `newCredentialIdentities` to the store.

## See Also

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`removeAllCredentialIdentities(_:)`](removeallcredentialidentities(__)~c74206.md) — Removes all existing credential identities from the store.
- [`removeCredentialIdentities(_:completion:)`](removecredentialidentities(__completion_)-67lcw~f58245.md) — Remove the given credential identities from the store.
- [`ASCredentialIdentity`](../ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`ASPasskeyCredentialIdentity`](../aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](../aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.
