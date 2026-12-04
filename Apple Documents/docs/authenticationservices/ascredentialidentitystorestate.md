---
title: "ASCredentialIdentityStoreState"
path: /documentation/authenticationservices/ascredentialidentitystorestate
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystorestate
kind: class
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialIdentityStoreState

*Class*

A representation of the state of a credential identity store.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
class ASCredentialIdentityStoreState
```

## Topics

### Checking the state

- [`isEnabled`](ascredentialidentitystorestate/isenabled.md) — A Boolean value indicating whether the credential identity store is enabled.
- [`supportsIncrementalUpdates`](ascredentialidentitystorestate/supportsincrementalupdates.md) — A Boolean value indicating whether the credential identity store supports incremental updates.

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

### Checking the state of the store

- [`getState(_:)`](ascredentialidentitystore/getstate(__)~66ea1d.md) — Gets the state of the credential identity store.
