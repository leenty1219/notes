---
title: "ASPasskeyCredentialIdentity"
path: /documentation/authenticationservices/aspasskeycredentialidentity
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASPasskeyCredentialIdentity

*Class*

A description that uniquely identifies a particular passkey credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class ASPasskeyCredentialIdentity
```

## Topics

### Creating a credential identity

- [`init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)`](aspasskeycredentialidentity/init(relyingpartyidentifier_username_credentialid_userhandle_recordidentifier_)-7u7p1~1b9b81.md) — Initializes a passkey credential identity.
- [`init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)`](aspasskeycredentialidentity/init(relyingpartyidentifier_username_credentialid_userhandle_recordidentifier_)-9iuhb~fad0b2.md) — Creates and initializes a passkey credential identity.

### Ordering credential identities

- [`rank`](aspasskeycredentialidentity/rank.md) — An indicator that enables you to prioritize credential identities relative to each other.

### Associating a user

- [`userName`](aspasskeycredentialidentity/username.md) — The username of this passkey credential.
- [`userHandle`](aspasskeycredentialidentity/userhandle.md) — The user handle of this passkey credential.

### Associating a relying party

- [`relyingPartyIdentifier`](aspasskeycredentialidentity/relyingpartyidentifier.md) — A string that identifies this identity’s relying party.

### Distinguishing identities

- [`credentialID`](aspasskeycredentialidentity/credentialid.md) — The credential identifier for this passkey credential identity.
- [`recordIdentifier`](aspasskeycredentialidentity/recordidentifier.md) — A string used to correlate this identity to a record in your app’s own database.

### Initializers

- [`init(coder:)`](aspasskeycredentialidentity/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASCredentialIdentity`](ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](ascredentialidentitystore/savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`replaceCredentialIdentities(_:completion:)`](ascredentialidentitystore/replacecredentialidentities(__completion_)~cc2746.md) — Replaces existing credential identities with new credential identities.
- [`removeAllCredentialIdentities(_:)`](ascredentialidentitystore/removeallcredentialidentities(__)~c74206.md) — Removes all existing credential identities from the store.
- [`removeCredentialIdentities(_:completion:)`](ascredentialidentitystore/removecredentialidentities(__completion_)-67lcw~f58245.md) — Remove the given credential identities from the store.
- [`ASCredentialIdentity`](ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`ASPasswordCredentialIdentity`](aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.
