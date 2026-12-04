---
title: "sign(_:algorithm:completion:)"
path: /documentation/localauthentication/laprivatekey/sign(_:algorithm:completion:)
url: https://developer.apple.com/documentation/localauthentication/laprivatekey/sign(_:algorithm:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# sign(_:algorithm:completion:)

*Instance Method*

Generates a digital signature for the data you supply.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func sign(_ data: Data, algorithm: SecKeyAlgorithm, completion handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func sign(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `data`: The data to sign. The data is usually the digest of applying a cryptographic hash function to some actual data.
- `algorithm`: An algorithm suitable for this data signing operation. For example, `ecdsaSignatureMessageX962SHA256`.
- `handler`: A completion handler to call when the signing operation completes.

  - **data**: The signature of the data you supply.
- **error**: An error object that indicates why the signing operation failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func sign(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Performing cryptographic operations

- [`decrypt(_:algorithm:completion:)`](decrypt(__algorithm_completion_)~fd7d9d.md) — Decrypts the data you supply with a given algorithm.
- [`exchangeKeys(publicKey:algorithm:parameters:completion:)`](exchangekeys(publickey_algorithm_parameters_completion_)~2a4f6b.md) — Performs a Diffie-Hellman style key exchange operation.
