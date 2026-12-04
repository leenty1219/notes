---
title: "LAPublicKey"
path: /documentation/localauthentication/lapublickey
url: https://developer.apple.com/documentation/localauthentication/lapublickey
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LAPublicKey

*Class*

The public portion of an asymmetric key pair.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LAPublicKey
```

## Topics

### Checking algorithm support

- [`canEncrypt(using:)`](lapublickey/canencrypt(using_)~9d2a6c.md) — Checks whether the algorithm you supply is valid for encrypting data with the key.
- [`canVerify(using:)`](lapublickey/canverify(using_)~3dce07.md) — Checks whether the algorithm you supply is valid for verifying signatures with the key.

### Performing cryptographic operations

- [`encrypt(_:algorithm:completion:)`](lapublickey/encrypt(__algorithm_completion_)~60e48d.md) — Encrypts the data you supply with a given algorithm.
- [`exportBytes(completion:)`](lapublickey/exportbytes(completion_)~8b9bc1.md) — Exports the data that represents a public key.
- [`verify(_:signature:algorithm:completion:)`](lapublickey/verify(__signature_algorithm_completion_)~4f8104.md) — Verifies a digital signature for the data you supply.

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

### Key pairs

- [`LAPrivateKey`](laprivatekey.md) — The private portion of an asymmetric key pair.
