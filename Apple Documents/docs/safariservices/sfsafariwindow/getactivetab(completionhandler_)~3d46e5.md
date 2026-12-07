---
title: "getActiveTab(completionHandler:)"
path: /documentation/safariservices/sfsafariwindow/getactivetab(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariwindow/getactivetab(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getActiveTab(completionHandler:)

*Instance Method*

Calls the completion handler with the active tab in the target window.

**Availability:** macOS 10.12+

```swift
func getActiveTab(completionHandler: @escaping @Sendable (SFSafariTab?) -> Void)
```
*Platforms: macOS*

```swift
func activeTab() async -> SFSafariTab?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block called after the active tab is retrieved.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func activeTab() async -> SFSafariTab?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Working with Tabs

- [`openTab(with:makeActiveIfPossible:completionHandler:)`](opentab(with_makeactiveifpossible_completionhandler_)~472f96.md) — Opens a tab at the end of the tab bar.
