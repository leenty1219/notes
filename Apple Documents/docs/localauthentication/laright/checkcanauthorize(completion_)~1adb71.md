---
title: "checkCanAuthorize(completion:)"
path: /documentation/localauthentication/laright/checkcanauthorize(completion:)
url: https://developer.apple.com/documentation/localauthentication/laright/checkcanauthorize(completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# checkCanAuthorize(completion:)

*Instance Method*

Checks whether the right has permission to perform authorization.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func checkCanAuthorize(completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func checkCanAuthorize() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `handler`: A completion handler called when the authorization check finishes.

  - **`error`**: If `nil`, the right can be authorized.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func checkCanAuthorize() async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Monitoring authorization status

- [`state`](state-swift.property.md) — The current authorization state for a right.
- [`LARight.State`](state-swift.enum.md) — The possible states for a right during authorization.
