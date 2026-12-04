---
title: "openWindow(with:completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/openwindow(with:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/openwindow(with:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# openWindow(with:completionHandler:)

*Type Method*

Opens a new window with the desired webpage.

**Availability:** macOS 10.12+

```swift
class func openWindow(with url: URL, completionHandler: (@Sendable (SFSafariWindow?) -> Void)? = nil)
```
*Platforms: macOS*

```swift
class func openWindow(with url: URL) async -> SFSafariWindow?
```
*Platforms: macOS*

## Parameters

- `url`: The URL to navigate to. The URL scheme must be `http` or `https`.
- `completionHandler`: A block to call when the URL is loaded in a new window.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func openWindow(with url: URL) async -> SFSafariWindow?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Working with Windows

- [`getActiveWindow(completionHandler:)`](getactivewindow(completionhandler_)~d2f1e8.md) — Calls the completion handler with the active browser window.
- [`showPreferencesForExtension(withIdentifier:completionHandler:)`](showpreferencesforextension(withidentifier_completionhandler_)~8576d7.md) — Launches Safari and opens the preferences panel for a Safari app extension.
