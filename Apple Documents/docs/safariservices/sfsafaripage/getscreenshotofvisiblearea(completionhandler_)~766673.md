---
title: "getScreenshotOfVisibleArea(completionHandler:)"
path: /documentation/safariservices/sfsafaripage/getscreenshotofvisiblearea(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafaripage/getscreenshotofvisiblearea(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getScreenshotOfVisibleArea(completionHandler:)

*Instance Method*

**Availability:** macOS 10.14.4+

```swift
func getScreenshotOfVisibleArea(completionHandler: @escaping @Sendable (NSImage?) -> Void)
```
*Platforms: macOS*

```swift
func screenshotOfVisibleArea() async -> NSImage?
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func screenshotOfVisibleArea() async -> NSImage?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Instance Methods

- [`getContainingTab(completionHandler:)`](getcontainingtab(completionhandler_)~f0affc.md)
