---
title: "authorize(localizedReason:completion:)"
path: /documentation/localauthentication/laright/authorize(localizedreason:completion:)
url: https://developer.apple.com/documentation/localauthentication/laright/authorize(localizedreason:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# authorize(localizedReason:completion:)

*Instance Method*

Performs an authorization on the right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func authorize(localizedReason: String, completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func authorize(localizedReason: String) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `localizedReason`: A reason for the authorization that the system displays to the user.
- `handler`: A completion handler called at the end of the authorization process.

  - **`error`**: If `nil`, the authorization is successful. Otherwise, the error contains information about the failure reason.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func authorize(localizedReason: String) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Authorizing a right

- [`init()`](init().md) — Creates a right using the default authorization requirements.
- [`init(requirement:)`](init(requirement_)~87e2ff.md) — Creates a right with the authentication requirements you supply.
- [`tag`](tag.md) — An integer you use to identify a right.
- [`authorize(localizedReason:in:completion:)`](authorize(localizedreason_in_completion_)~32b34b.md) — Performs an authorization on the right with a window context you supply.
