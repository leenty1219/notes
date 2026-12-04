---
title: "ASCredentialIdentity"
path: /documentation/authenticationservices/ascredentialidentity
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentity
kind: protocol
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASCredentialIdentity

*Protocol*

A protocol that credential identity classes conform to that uniquely identifies credentials.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
protocol ASCredentialIdentity : NSObjectProtocol
```

## Topics

### Ordering credential identities

- [`rank`](ascredentialidentity/rank.md) — An indicator that enables you to prioritize credential identities relative to each other.

### Associating a user

- [`user`](ascredentialidentity/user.md) — The username associated with this credential.

### Distinguishing identities

- [`recordIdentifier`](ascredentialidentity/recordidentifier.md) — A string used to correlate this identity to a record in your app’s own database.
- [`serviceIdentifier`](ascredentialidentity/serviceidentifier.md) — An identifier that helps the system know with which apps or websites to associate this credential.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`ASOneTimeCodeCredentialIdentity`](asonetimecodecredentialidentity.md)
- [`ASPasskeyCredentialIdentity`](aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.

## See Also

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](ascredentialidentitystore/savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`replaceCredentialIdentities(_:completion:)`](ascredentialidentitystore/replacecredentialidentities(__completion_)~cc2746.md) — Replaces existing credential identities with new credential identities.
- [`removeAllCredentialIdentities(_:)`](ascredentialidentitystore/removeallcredentialidentities(__)~c74206.md) — Removes all existing credential identities from the store.
- [`removeCredentialIdentities(_:completion:)`](ascredentialidentitystore/removecredentialidentities(__completion_)-67lcw~f58245.md) — Remove the given credential identities from the store.
- [`ASPasskeyCredentialIdentity`](aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.
