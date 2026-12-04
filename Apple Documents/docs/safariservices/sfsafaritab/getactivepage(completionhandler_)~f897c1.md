---
title: "getActivePage(completionHandler:)"
path: /documentation/safariservices/sfsafaritab/getactivepage(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritab/getactivepage(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getActivePage(completionHandler:)

*Instance Method*

Calls the completion handler passing the active page in the tab.

**Availability:** macOS 10.12+

```swift
func getActivePage(completionHandler: @escaping @Sendable (SFSafariPage?) -> Void)
```
*Platforms: macOS*

```swift
func activePage() async -> SFSafariPage?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block to call when the active page is retrieved.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func activePage() async -> SFSafariPage?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Accessing Pages

- [`getPagesWithCompletionHandler(_:)`](getpageswithcompletionhandler(__)~26a78c.md) — Calls the completion handler with all of the tab’s active and preloading pages.
