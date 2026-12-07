---
title: "getContainingTab(completionHandler:)"
path: /documentation/safariservices/sfsafaripage/getcontainingtab(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafaripage/getcontainingtab(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getContainingTab(completionHandler:)

*Instance Method*

**Availability:** macOS 10.14.4+

```swift
func getContainingTab(completionHandler: @escaping @Sendable (SFSafariTab) -> Void)
```
*Platforms: macOS*

```swift
func containingTab() async -> SFSafariTab
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func containingTab() async -> SFSafariTab
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Instance Methods

- [`getScreenshotOfVisibleArea(completionHandler:)`](getscreenshotofvisiblearea(completionhandler_)~766673.md)
