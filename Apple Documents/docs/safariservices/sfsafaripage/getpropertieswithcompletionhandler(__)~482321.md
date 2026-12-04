---
title: "getPropertiesWithCompletionHandler(_:)"
path: /documentation/safariservices/sfsafaripage/getpropertieswithcompletionhandler(_:)
url: https://developer.apple.com/documentation/safariservices/sfsafaripage/getpropertieswithcompletionhandler(_:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getPropertiesWithCompletionHandler(_:)

*Instance Method*

Retrieves the properties of the webpage.

**Availability:** macOS 10.12+

```swift
func getPropertiesWithCompletionHandler(_ completionHandler: @escaping @Sendable (SFSafariPageProperties?) -> Void)
```
*Platforms: macOS*

```swift
func properties() async -> SFSafariPageProperties?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block to call when the properties object is returned.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func properties() async -> SFSafariPageProperties?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

If the extension cannot access the page—for example, the extension has web access permissions set to `None` in the Info.plist—the properties object passed to the completion handler is `nil`. See [`SFSafariPageProperties`](../sfsafaripageproperties.md).
