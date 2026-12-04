---
title: "decrypt(_:algorithm:completion:)"
path: /documentation/localauthentication/laprivatekey/decrypt(_:algorithm:completion:)
url: https://developer.apple.com/documentation/localauthentication/laprivatekey/decrypt(_:algorithm:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# decrypt(_:algorithm:completion:)

*Instance Method*

Decrypts the data you supply with a given algorithm.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func decrypt(_ data: Data, algorithm: SecKeyAlgorithm, completion handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func decrypt(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `data`: The data to decrypt.
- `algorithm`: The algorithm to use to decrypt the data.
- `handler`: A completion handler to call when the decryption operation completes.

  - **`data`**: The decrypted data.
- **`error`**: An error object that indicates why the decryption failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func decrypt(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Performing cryptographic operations

- [`exchangeKeys(publicKey:algorithm:parameters:completion:)`](exchangekeys(publickey_algorithm_parameters_completion_)~2a4f6b.md) — Performs a Diffie-Hellman style key exchange operation.
- [`sign(_:algorithm:completion:)`](sign(__algorithm_completion_)~79121c.md) — Generates a digital signature for the data you supply.
