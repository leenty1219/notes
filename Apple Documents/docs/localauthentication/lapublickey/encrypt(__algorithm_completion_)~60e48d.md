---
title: "encrypt(_:algorithm:completion:)"
path: /documentation/localauthentication/lapublickey/encrypt(_:algorithm:completion:)
url: https://developer.apple.com/documentation/localauthentication/lapublickey/encrypt(_:algorithm:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# encrypt(_:algorithm:completion:)

*Instance Method*

Encrypts the data you supply with a given algorithm.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func encrypt(_ data: Data, algorithm: SecKeyAlgorithm, completion handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func encrypt(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `data`: The data to encrypt.
- `algorithm`: The algorithm to use to encrypt the data.
- `handler`: A completion handler to call when the encryption operation completes.

  - **`data`**: The encrypted data.
- **`error`**: An error object that indicates why the encryption failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func encrypt(_ data: Data, algorithm: SecKeyAlgorithm) async throws -> Data
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Performing cryptographic operations

- [`exportBytes(completion:)`](exportbytes(completion_)~8b9bc1.md) — Exports the data that represents a public key.
- [`verify(_:signature:algorithm:completion:)`](verify(__signature_algorithm_completion_)~4f8104.md) — Verifies a digital signature for the data you supply.
