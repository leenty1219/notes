---
title: "additionalRequestHeaders(for:completionHandler:)"
path: /documentation/safariservices/sfsafariextensionhandling/additionalrequestheaders(for:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/additionalrequestheaders(for:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.13.4+"
---

# additionalRequestHeaders(for:completionHandler:)

*Instance Method*

**Availability:** macOS 10.13.4+

```swift
optional func additionalRequestHeaders(for url: URL, completionHandler: @escaping @Sendable ([String : String]?) -> Void)
```
*Platforms: macOS*

```swift
optional func additionalRequestHeaders(for url: URL) async -> [String : String]?
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> optional func additionalRequestHeaders(for url: URL) async -> [String : String]?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
