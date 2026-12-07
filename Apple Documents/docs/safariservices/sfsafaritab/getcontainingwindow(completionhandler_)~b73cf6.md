---
title: "getContainingWindow(completionHandler:)"
path: /documentation/safariservices/sfsafaritab/getcontainingwindow(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritab/getcontainingwindow(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getContainingWindow(completionHandler:)

*Instance Method*

**Availability:** macOS 10.14.4+

```swift
func getContainingWindow(completionHandler: @escaping @Sendable (SFSafariWindow?) -> Void)
```
*Platforms: macOS*

```swift
func containingWindow() async -> SFSafariWindow?
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func containingWindow() async -> SFSafariWindow?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Instance Methods

- [`close()`](close().md)
- [`navigate(to:)`](navigate(to_)~2b4909.md)
