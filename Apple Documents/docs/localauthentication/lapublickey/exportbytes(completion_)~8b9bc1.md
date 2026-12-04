---
title: "exportBytes(completion:)"
path: /documentation/localauthentication/lapublickey/exportbytes(completion:)
url: https://developer.apple.com/documentation/localauthentication/lapublickey/exportbytes(completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# exportBytes(completion:)

*Instance Method*

Exports the data that represents a public key.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func exportBytes(completion handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
var bytes: Data { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `handler`: A completion handler to call when the export operation completes.

  - **`data`**: The data that represents the public key.
- **`error`**: An error object that indicates why the export operation failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> var bytes: Data { get async throws }
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Performing cryptographic operations

- [`encrypt(_:algorithm:completion:)`](encrypt(__algorithm_completion_)~60e48d.md) — Encrypts the data you supply with a given algorithm.
- [`verify(_:signature:algorithm:completion:)`](verify(__signature_algorithm_completion_)~4f8104.md) — Verifies a digital signature for the data you supply.
