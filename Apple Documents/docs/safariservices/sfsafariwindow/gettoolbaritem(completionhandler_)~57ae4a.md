---
title: "getToolbarItem(completionHandler:)"
path: /documentation/safariservices/sfsafariwindow/gettoolbaritem(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariwindow/gettoolbaritem(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getToolbarItem(completionHandler:)

*Instance Method*

Gets the extension’s toolbar item from the target window.

**Availability:** macOS 10.12+

```swift
func getToolbarItem(completionHandler: @escaping @Sendable (SFSafariToolbarItem?) -> Void)
```
*Platforms: macOS*

```swift
func toolbarItem() async -> SFSafariToolbarItem?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block called after the toolbar item is retrieved.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func toolbarItem() async -> SFSafariToolbarItem?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
