---
title: "clearWebsiteData(completionHandler:)"
path: /documentation/safariservices/sfsafariviewcontroller/datastore/clearwebsitedata(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/datastore/clearwebsitedata(completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+"
---

# clearWebsiteData(completionHandler:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+

```swift
func clearWebsiteData(completionHandler completion: (@Sendable () -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func clearWebsiteData() async
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func clearWebsiteData() async
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../../swift/calling-objective-c-apis-asynchronously.md).
