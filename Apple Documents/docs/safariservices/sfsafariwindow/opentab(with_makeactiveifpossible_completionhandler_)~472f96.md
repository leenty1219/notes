---
title: "openTab(with:makeActiveIfPossible:completionHandler:)"
path: /documentation/safariservices/sfsafariwindow/opentab(with:makeactiveifpossible:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariwindow/opentab(with:makeactiveifpossible:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# openTab(with:makeActiveIfPossible:completionHandler:)

*Instance Method*

Opens a tab at the end of the tab bar.

**Availability:** macOS 10.12+

```swift
func openTab(with url: URL, makeActiveIfPossible activateTab: Bool, completionHandler: (@Sendable (SFSafariTab?) -> Void)? = nil)
```
*Platforms: macOS*

```swift
func openTab(with url: URL, makeActiveIfPossible activateTab: Bool) async -> SFSafariTab?
```
*Platforms: macOS*

## Parameters

- `url`: The URL to navigate to.
- `activateTab`: [`true`](../../swift/true.md) to make the tab active; otherwise [`false`](../../swift/false.md).
- `completionHandler`: A block called after the tab is opened.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func openTab(with url: URL, makeActiveIfPossible activateTab: Bool) async -> SFSafariTab?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

If the extension cannot access the URL, no tab is opened.

## See Also

### Working with Tabs

- [`getActiveTab(completionHandler:)`](getactivetab(completionhandler_)~3d46e5.md) — Calls the completion handler with the active tab in the target window.
