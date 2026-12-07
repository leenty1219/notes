---
title: "activate(completionHandler:)"
path: /documentation/safariservices/sfsafaritab/activate(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritab/activate(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# activate(completionHandler:)

*Instance Method*

Activates the tab.

**Availability:** macOS 10.12+

```swift
func activate(completionHandler: (@Sendable () -> Void)? = nil)
```
*Platforms: macOS*

```swift
func activate() async
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block to call when the tab is activated.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func activate() async
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
