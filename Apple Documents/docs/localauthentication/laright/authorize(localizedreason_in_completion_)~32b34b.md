---
title: "authorize(localizedReason:in:completion:)"
path: /documentation/localauthentication/laright/authorize(localizedreason:in:completion:)
url: https://developer.apple.com/documentation/localauthentication/laright/authorize(localizedreason:in:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, macOS 13.0+, visionOS 1.0+"
---

# authorize(localizedReason:in:completion:)

*Instance Method*

Performs an authorization on the right with a window context you supply.

**Availability:** iOS 16.0+, iPadOS 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func authorize(localizedReason: String, in presentationContext: LAPresentationContext, completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func authorize(localizedReason: String, in presentationContext: LAPresentationContext) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func authorize(localizedReason: String, in presentationContext: LAPresentationContext) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Authorizing a right

- [`init()`](init().md) — Creates a right using the default authorization requirements.
- [`init(requirement:)`](init(requirement_)~87e2ff.md) — Creates a right with the authentication requirements you supply.
- [`tag`](tag.md) — An integer you use to identify a right.
- [`authorize(localizedReason:completion:)`](authorize(localizedreason_completion_)~9da47d.md) — Performs an authorization on the right.
