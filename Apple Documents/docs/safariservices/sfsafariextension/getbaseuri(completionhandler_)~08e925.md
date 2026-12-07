---
title: "getBaseURI(completionHandler:)"
path: /documentation/safariservices/sfsafariextension/getbaseuri(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextension/getbaseuri(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getBaseURI(completionHandler:)

*Type Method*

**Availability:** macOS 10.14.4+

```swift
class func getBaseURI(completionHandler: @escaping @Sendable (URL?) -> Void)
```
*Platforms: macOS*

```swift
class func baseURI() async -> URL?
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func baseURI() async -> URL?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
