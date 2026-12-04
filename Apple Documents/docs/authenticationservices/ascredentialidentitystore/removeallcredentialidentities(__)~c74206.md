---
title: "removeAllCredentialIdentities(_:)"
path: /documentation/authenticationservices/ascredentialidentitystore/removeallcredentialidentities(_:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/removeallcredentialidentities(_:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# removeAllCredentialIdentities(_:)

*Instance Method*

Removes all existing credential identities from the store.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func removeAllCredentialIdentities(_ completion: (@Sendable (Bool, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func removeAllCredentialIdentities() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completion`: An optional completion handler called after removing all existing credential identities. If the operation fails, an error with domain [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) is provided and none of the existing credential identities are removed from the store.

## See Also

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`replaceCredentialIdentities(_:completion:)`](replacecredentialidentities(__completion_)~cc2746.md) — Replaces existing credential identities with new credential identities.
- [`removeCredentialIdentities(_:completion:)`](removecredentialidentities(__completion_)-67lcw~f58245.md) — Remove the given credential identities from the store.
- [`ASCredentialIdentity`](../ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`ASPasskeyCredentialIdentity`](../aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](../aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.
