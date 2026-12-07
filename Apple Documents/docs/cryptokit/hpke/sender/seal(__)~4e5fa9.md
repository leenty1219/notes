---
title: "seal(_:)"
path: /documentation/cryptokit/hpke/sender/seal(_:)
url: https://developer.apple.com/documentation/cryptokit/hpke/sender/seal(_:)
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# seal(_:)

*Instance Method*

Encrypts the given cleartext message.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
mutating func seal<M>(_ msg: M) throws -> Data where M : DataProtocol
```

## Parameters

- `msg`: The cleartext message to encrypt.

## Return Value

The ciphertext for the recipient to decrypt.

## Discussion

You can call this method multiple times to encrypt a series of messages. When using this method, you need to supply ciphertext messages to the decryption code on the receiving side in the same order as you encrypt them.

> **Note**
>
> The system throws errors from [`HPKE.Errors`](../errors.md) when it encounters them.
