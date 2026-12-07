---
title: "verify(_:signature:algorithm:completion:)"
path: /documentation/localauthentication/lapublickey/verify(_:signature:algorithm:completion:)
url: https://developer.apple.com/documentation/localauthentication/lapublickey/verify(_:signature:algorithm:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# verify(_:signature:algorithm:completion:)

*Instance Method*

Verifies a digital signature for the data you supply.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func verify(_ signedData: Data, signature: Data, algorithm: SecKeyAlgorithm, completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func verify(_ signedData: Data, signature: Data, algorithm: SecKeyAlgorithm) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `signedData`: The signed data.
- `signature`: The signature of the data.
- `algorithm`: An algorithm suitable for verifying signatures with this public key.
- `handler`: A completion handler to call when the verification operation completes.

  - **`error`**: An error object that indicates why the verification operation failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func verify(_ signedData: Data, signature: Data, algorithm: SecKeyAlgorithm) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Performing cryptographic operations

- [`encrypt(_:algorithm:completion:)`](encrypt(__algorithm_completion_)~60e48d.md) — Encrypts the data you supply with a given algorithm.
- [`exportBytes(completion:)`](exportbytes(completion_)~8b9bc1.md) — Exports the data that represents a public key.
