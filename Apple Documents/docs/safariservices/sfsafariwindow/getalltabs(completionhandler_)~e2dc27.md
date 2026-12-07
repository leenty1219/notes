---
title: "getAllTabs(completionHandler:)"
path: /documentation/safariservices/sfsafariwindow/getalltabs(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariwindow/getalltabs(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.14.4+"
---

# getAllTabs(completionHandler:)

*Instance Method*

**Availability:** macOS 10.14.4+

```swift
func getAllTabs(completionHandler: @escaping @Sendable ([SFSafariTab]) -> Void)
```
*Platforms: macOS*

```swift
func allTabs() async -> [SFSafariTab]
```
*Platforms: macOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func allTabs() async -> [SFSafariTab]
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Instance Methods

- [`close()`](close().md)
