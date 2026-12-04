---
title: "removeCredentialIdentities(_:completion:)"
path: /documentation/authenticationservices/ascredentialidentitystore/removecredentialidentities(_:completion:)-67lcw
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/removecredentialidentities(_:completion:)-67lcw
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# removeCredentialIdentities(_:completion:)

*Instance Method*

Remove the given credential identities from the store.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func removeCredentialIdentities(_ credentialIdentities: [any ASCredentialIdentity], completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func removeCredentialIdentities(_ credentialIdentities: [any ASCredentialIdentity]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `credentialIdentities`: A list of credential identities to remove.
- `completion`: An optional completion handler that runs when the operation finishes.

## Discussion

Call this method if the credential store supports incremental updates to remove previously-added credential identities. On failure, this method calls the callback with an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) and doesn’t remove any of the objects in `credentialIdentities` from the store.

## See Also

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`replaceCredentialIdentities(_:completion:)`](replacecredentialidentities(__completion_)~cc2746.md) — Replaces existing credential identities with new credential identities.
- [`removeAllCredentialIdentities(_:)`](removeallcredentialidentities(__)~c74206.md) — Removes all existing credential identities from the store.
- [`ASCredentialIdentity`](../ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`ASPasskeyCredentialIdentity`](../aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](../aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.
