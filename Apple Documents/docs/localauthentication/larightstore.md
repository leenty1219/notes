---
title: "LARightStore"
path: /documentation/localauthentication/larightstore
url: https://developer.apple.com/documentation/localauthentication/larightstore
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LARightStore

*Class*

A container for data protected by a right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LARightStore
```

## Overview

Use an [`LARightStore`](larightstore.md) along with an [`LARight`](laright.md) to make secrets accessible only after certain conditions, including authentication, are met. Storing secrets this way lets you tie the availability of sensitive resources to the authorization status of the user.

The following stores a named access token behind the default authorization requirements:

```swift
func storeBackendAccessToken(_ token: Data) async throws {
    let loginRight = LARight()
    _ = try await LARightStore.shared.saveRight(loginRight, identifier: "access-token", secret: token)
}
```

The system stores your secret in the keychain and protects it with a unique key in the Secure Enclave. The system associates the key with your right and with an access control list that ensures that the data is only accessible after your access requirements are met.

You can retrieve stored secrets later using the right’s identifier:

```swift
func fetchBackendAccessToken() async throws -> Data {
    let loginRight = try await LARightStore.shared.right(forIdentifier: "access-token")

    // Authorize the right or else the secret is unavailable.
    try await loginRight.authorize(localizedReason: "Access sandcastle competition server")
    return try await loginRight.secret.rawData
}
```

## Topics

### Accessing rights

- [`shared`](larightstore/shared.md) — A shared object that stores rights.
- [`right(forIdentifier:completion:)`](larightstore/right(foridentifier_completion_)~ceddd0.md) — Fetches a previously stored right from the shared right store.

### Storing rights

- [`saveRight(_:identifier:completion:)`](larightstore/saveright(__identifier_completion_)~93fb68.md) — Saves a right to a persistent right store.
- [`saveRight(_:identifier:secret:completion:)`](larightstore/saveright(__identifier_secret_completion_)~8673a6.md) — Saves a right to a persistent store along with secret data you supply.

### Removing stored rights

- [`removeRight(_:completion:)`](larightstore/removeright(__completion_)~fe60c8.md) — Removes a right from the right store given an instance of that right.
- [`removeRight(forIdentifier:completion:)`](larightstore/removeright(foridentifier_completion_)~6cdf9b.md) — Removes a right from the right store given its unique identifier.
- [`removeAllRights(completion:)`](larightstore/removeallrights(completion_)~66d524.md) — Removes all rights associated with this client from the right store.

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

### Persistence

- [`LAPersistedRight`](lapersistedright.md) — A right that gates access to a key and a secret.
- [`LASecret`](lasecret.md) — Data that’s protected by a persisted right.
