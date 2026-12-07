---
title: "deauthorize(completion:)"
path: /documentation/localauthentication/laright/deauthorize(completion:)
url: https://developer.apple.com/documentation/localauthentication/laright/deauthorize(completion:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# deauthorize(completion:)

*Instance Method*

Invalidates a previously authorized right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func deauthorize(completion handler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func deauthorize() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func deauthorize() async
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
