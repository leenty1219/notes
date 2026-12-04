---
title: "removeRight(_:completion:)"
path: /documentation/localauthentication/larightstore/removeright(_:completion:)
url: https://developer.apple.com/documentation/localauthentication/larightstore/removeright(_:completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# removeRight(_:completion:)

*Instance Method*

Removes a right from the right store given an instance of that right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func removeRight(_ right: LAPersistedRight, completion handler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func removeRight(_ right: LAPersistedRight) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `right`: An instance that represents the right to remove.
- `handler`: A completion handler to call when the removal operation completes.

  - **`error`**: An error object that indicates why the removal operation failed, or `nil` if it succeeded.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func removeRight(_ right: LAPersistedRight) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

Removing a right also removes any resources stored along with the right, such as secrets.

## See Also

### Removing stored rights

- [`removeRight(forIdentifier:completion:)`](removeright(foridentifier_completion_)~6cdf9b.md) — Removes a right from the right store given its unique identifier.
- [`removeAllRights(completion:)`](removeallrights(completion_)~66d524.md) — Removes all rights associated with this client from the right store.
