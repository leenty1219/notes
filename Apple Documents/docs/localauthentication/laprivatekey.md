---
title: "LAPrivateKey"
path: /documentation/localauthentication/laprivatekey
url: https://developer.apple.com/documentation/localauthentication/laprivatekey
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LAPrivateKey

*Class*

The private portion of an asymmetric key pair.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LAPrivateKey
```

## Topics

### Accessing the associated public key

- [`publicKey`](laprivatekey/publickey.md) — The public key that corresponds with the private key in a key pair.

### Checking algorithm support

- [`canDecrypt(using:)`](laprivatekey/candecrypt(using_)~1bd1c2.md) — Checks whether the algorithm you supply is valid for decrypting data with the key.
- [`canExchangeKeys(using:)`](laprivatekey/canexchangekeys(using_)~fa7b91.md) — Checks whether the algorithm you supply is valid for performing key exchanges.
- [`canSign(using:)`](laprivatekey/cansign(using_)~84719a.md) — Checks whether the algorithm you supply is valid for signing data with the key.

### Performing cryptographic operations

- [`decrypt(_:algorithm:completion:)`](laprivatekey/decrypt(__algorithm_completion_)~fd7d9d.md) — Decrypts the data you supply with a given algorithm.
- [`exchangeKeys(publicKey:algorithm:parameters:completion:)`](laprivatekey/exchangekeys(publickey_algorithm_parameters_completion_)~2a4f6b.md) — Performs a Diffie-Hellman style key exchange operation.
- [`sign(_:algorithm:completion:)`](laprivatekey/sign(__algorithm_completion_)~79121c.md) — Generates a digital signature for the data you supply.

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

- [`LAPublicKey`](lapublickey.md) — The public portion of an asymmetric key pair.
