---
title: "getAllWindows(completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/getallwindows(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/getallwindows(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getAllWindows(completionHandler:)

*Type Method*

**Availability:** macOS 10.14.4+

```swift
class func getAllWindows(completionHandler: @escaping @Sendable ([SFSafariWindow]) -> Void)
```
*Platforms: macOS*

```swift
class func allWindows() async -> [SFSafariWindow]
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func allWindows() async -> [SFSafariWindow]
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Type Methods

- [`getHostApplication(completionHandler:)`](gethostapplication(completionhandler_)~4cae4b.md)
