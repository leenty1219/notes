---
title: "getHostApplication(completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/gethostapplication(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/gethostapplication(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.13+"
---

# getHostApplication(completionHandler:)

*Type Method*

**Availability:** macOS 10.13+

```swift
class func getHostApplication(completionHandler: @escaping @Sendable (NSRunningApplication) -> Void)
```
*Platforms: macOS*

```swift
class func hostApplication() async -> NSRunningApplication
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func hostApplication() async -> NSRunningApplication
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Type Methods

- [`getAllWindows(completionHandler:)`](getallwindows(completionhandler_)~9e418a.md)
