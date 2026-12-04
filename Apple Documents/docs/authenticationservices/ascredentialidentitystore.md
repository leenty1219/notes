---
title: "ASCredentialIdentityStore"
path: /documentation/authenticationservices/ascredentialidentitystore
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore
kind: class
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialIdentityStore

*Class*

A container that your extension fills to provide credentials through the QuickType bar.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
class ASCredentialIdentityStore
```

## Overview

Make credential identities available to users directly as AutoFill suggestions by adding them to the [`shared`](ascredentialidentitystore/shared.md) instance of the identity store. You can add identities during configuration in your extension’s override of the [`prepareInterfaceForExtensionConfiguration()`](ascredentialproviderviewcontroller/prepareinterfaceforextensionconfiguration().md) method. You can also update the shared store from within your extension’s host app.

Be sure to update the shared store whenever your app’s database changes to avoid showing stale identities as AutoFill suggestions. Take advantage of the incremental change methods [`saveCredentialIdentities(_:completion:)`](ascredentialidentitystore/savecredentialidentities(__completion_)-1bbx6~c42e4b.md) and [`removeCredentialIdentities(_:completion:)`](ascredentialidentitystore/removecredentialidentities(__completion_)-67lcw~f58245.md) to avoid rewriting the entire store every time you need to make a change.

You can fetch previously saved credential identities with [`credentialIdentities(forService:credentialIdentityTypes:)`](ascredentialidentitystore/credentialidentities(forservice_credentialidentitytypes_)~7fb05a.md). Call this method when preparing to store a credential to check whether your app has a saved credential for this domain.

When the user disables your extension, the system clears and disables your shared store. So before making updates, check to see that the store’s enabled to avoid unnecessary activity:

**Swift**

```swift
let store = ASCredentialIdentityStore.shared
store.getState { state in
    if state.isEnabled {
        // Add, remove, or update identities.
    }
}
```

**Objective-C**

```objc
ASCredentialIdentityStore *store = [ASCredentialIdentityStore sharedStore];
[store getCredentialIdentityStoreStateWithCompletion:^(ASCredentialIdentityStoreState * _Nonnull state) {
    if (state.enabled) {
        // Add, remove, or update identities.
    }
}];
```

## Topics

### Getting the shared store

- [`shared`](ascredentialidentitystore/shared.md) — The shared credential identity store.

### Checking the state of the store

- [`getState(_:)`](ascredentialidentitystore/getstate(__)~66ea1d.md) — Gets the state of the credential identity store.
- [`ASCredentialIdentityStoreState`](ascredentialidentitystorestate.md) — A representation of the state of a credential identity store.

### Adding and removing credential identities

- [`saveCredentialIdentities(_:completion:)`](ascredentialidentitystore/savecredentialidentities(__completion_)-1bbx6~c42e4b.md) — Save the supplied credential identities to the store.
- [`replaceCredentialIdentities(_:completion:)`](ascredentialidentitystore/replacecredentialidentities(__completion_)~cc2746.md) — Replaces existing credential identities with new credential identities.
- [`removeAllCredentialIdentities(_:)`](ascredentialidentitystore/removeallcredentialidentities(__)~c74206.md) — Removes all existing credential identities from the store.
- [`removeCredentialIdentities(_:completion:)`](ascredentialidentitystore/removecredentialidentities(__completion_)-67lcw~f58245.md) — Remove the given credential identities from the store.
- [`ASCredentialIdentity`](ascredentialidentity.md) — A protocol that credential identity classes conform to that uniquely identifies credentials.
- [`ASPasskeyCredentialIdentity`](aspasskeycredentialidentity.md) — A description that uniquely identifies a particular passkey credential.
- [`ASPasswordCredentialIdentity`](aspasswordcredentialidentity.md) — A description that uniquely identifies a particular password credential.

### Fetching saved credential identities

- [`credentialIdentities(forService:credentialIdentityTypes:)`](ascredentialidentitystore/credentialidentities(forservice_credentialidentitytypes_)~7fb05a.md) — Retrieves an array of all previously saved credential identities in the store for your extension.
- [`ASCredentialServiceIdentifier`](ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialIdentityStore.IdentityTypes`](ascredentialidentitystore/identitytypes.md) — The defined identity types for use in retrieving credentials.

### Recognizing errors

- [`ASCredentialIdentityStoreError`](ascredentialidentitystoreerror.md) — A credential identity store error.
- [`ASCredentialIdentityStoreErrorDomain`](ascredentialidentitystoreerrordomain.md) — The domain for a credential identity store error.
- [`ASCredentialIdentityStoreError.Code`](ascredentialidentitystoreerror/code.md) — Constants that represent credential identity store error codes.

### Deprecated methods

- [`saveCredentialIdentities(_:completion:)`](ascredentialidentitystore/savecredentialidentities(__completion_)-5vs4m~2bc8c0.md) — Saves the given credential identities to the store. *(deprecated)*
- [`replaceCredentialIdentities(with:completion:)`](ascredentialidentitystore/replacecredentialidentities(with_completion_)~eb565b.md) — Replaces existing credential identities with new credential identities. *(deprecated)*
- [`removeCredentialIdentities(_:completion:)`](ascredentialidentitystore/removecredentialidentities(__completion_)-2ygnf~de6cfb.md) — Removes the given credential identities from the store. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuring the credential provider extension

- [`prepareInterfaceForExtensionConfiguration()`](ascredentialproviderviewcontroller/prepareinterfaceforextensionconfiguration().md) — Prepares the interface to enable the user to configure the extension.
