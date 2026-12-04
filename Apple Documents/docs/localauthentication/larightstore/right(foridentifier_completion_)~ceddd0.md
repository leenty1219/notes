---
title: "right(forIdentifier:completion:)"
path: /documentation/localauthentication/larightstore/right(foridentifier:completion:)
url: https://developer.apple.com/documentation/localauthentication/larightstore/right(foridentifier:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# right(forIdentifier:completion:)

*Instance Method*

Fetches a previously stored right from the shared right store.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func right(forIdentifier identifier: String, completion handler: @escaping @Sendable (LAPersistedRight?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func right(forIdentifier identifier: String) async throws -> LAPersistedRight
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `identifier`: The unique identifier of the right.
- `handler`: A completion handler to call when the right access completes.

  - **`right`**: The right that matches the `identifier` you supply.
- **`error`**: An error object that indicates why the `right` parameter is `nil`, or `nil` if the right parameter is non-`nil`.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func right(forIdentifier identifier: String) async throws -> LAPersistedRight
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Accessing rights

- [`shared`](shared.md) — A shared object that stores rights.
