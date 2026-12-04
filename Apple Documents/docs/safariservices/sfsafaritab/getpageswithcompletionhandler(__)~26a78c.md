---
title: "getPagesWithCompletionHandler(_:)"
path: /documentation/safariservices/sfsafaritab/getpageswithcompletionhandler(_:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritab/getpageswithcompletionhandler(_:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getPagesWithCompletionHandler(_:)

*Instance Method*

Calls the completion handler with all of the tab’s active and preloading pages.

**Availability:** macOS 10.12+

```swift
func getPagesWithCompletionHandler(_ completionHandler: @escaping @Sendable ([SFSafariPage]?) -> Void)
```
*Platforms: macOS*

```swift
func pages() async -> [SFSafariPage]?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block to call when the tab’s pages are retrieved.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func pages() async -> [SFSafariPage]?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

The tab’s pages include the active page and other pages that Safari might be loading in the background; for example, Top Hits.

## See Also

### Accessing Pages

- [`getActivePage(completionHandler:)`](getactivepage(completionhandler_)~f897c1.md) — Calls the completion handler passing the active page in the tab.
