---
title: "exchangeKeys(publicKey:algorithm:parameters:completion:)"
path: /documentation/localauthentication/laprivatekey/exchangekeys(publickey:algorithm:parameters:completion:)
url: https://developer.apple.com/documentation/localauthentication/laprivatekey/exchangekeys(publickey:algorithm:parameters:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# exchangeKeys(publicKey:algorithm:parameters:completion:)

*Instance Method*

Performs a Diffie-Hellman style key exchange operation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func exchangeKeys(publicKey: Data, algorithm: SecKeyAlgorithm, parameters: [AnyHashable : Any], completion handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func exchangeKeys(publicKey: Data, algorithm: SecKeyAlgorithm, parameters: [AnyHashable : Any]) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `publicKey`: The remote party’s public key.
- `algorithm`: An algorithm suitable for performing this key exchange. For example, `ecdhKeyExchangeCofactorX963SHA256`.
- `parameters`: A dictionary with parameters for this key exchange.
- `handler`: A completion handler to call when the key exchange operation completes.

  - **data**: The result of the key exchange operation.
- **error**: An error object that indicates why the key exchange failed, or `nil` if the exchange succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func exchangeKeys(publicKey: Data, algorithm: SecKeyAlgorithm, parameters: [AnyHashable : Any]) async throws -> Data
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

The algorithm you use determines the parameters in the dictionary that are required or optional. For more information, see [`SecKeyKeyExchangeParameter`](../../security/seckeykeyexchangeparameter.md).

## See Also

### Performing cryptographic operations

- [`decrypt(_:algorithm:completion:)`](decrypt(__algorithm_completion_)~fd7d9d.md) — Decrypts the data you supply with a given algorithm.
- [`sign(_:algorithm:completion:)`](sign(__algorithm_completion_)~79121c.md) — Generates a digital signature for the data you supply.
