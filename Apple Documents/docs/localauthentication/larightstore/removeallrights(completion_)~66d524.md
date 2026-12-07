---
title: "removeAllRights(completion:)"
path: /documentation/localauthentication/larightstore/removeallrights(completion:)
url: https://developer.apple.com/documentation/localauthentication/larightstore/removeallrights(completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# removeAllRights(completion:)

*Instance Method*

Removes all rights associated with this client from the right store.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func removeAllRights(completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func removeAllRights() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `handler`: A completion handler to call when the removal operation completes.

  - **`error`**: An error object that indicates why the removal operation failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func removeAllRights() async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

Removing rights also removes any resources stored along with the rights, such as secrets.

## See Also

### Removing stored rights

- [`removeRight(_:completion:)`](removeright(__completion_)~fe60c8.md) — Removes a right from the right store given an instance of that right.
- [`removeRight(forIdentifier:completion:)`](removeright(foridentifier_completion_)~6cdf9b.md) — Removes a right from the right store given its unique identifier.
