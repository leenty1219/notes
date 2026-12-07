---
title: "getActiveWindow(completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/getactivewindow(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/getactivewindow(completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getActiveWindow(completionHandler:)

*Type Method*

Calls the completion handler with the active browser window.

**Availability:** macOS 10.12+

```swift
class func getActiveWindow(completionHandler: @escaping @Sendable (SFSafariWindow?) -> Void)
```
*Platforms: macOS*

```swift
class func activeWindow() async -> SFSafariWindow?
```
*Platforms: macOS*

## Parameters

- `completionHandler`: A block to call when the active browser window is returned.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func activeWindow() async -> SFSafariWindow?
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

If there is no active Safari window, the value of `activeWindow` is `nil`, and the completion handler is not called.

## See Also

### Working with Windows

- [`openWindow(with:completionHandler:)`](openwindow(with_completionhandler_)~7d4165.md) — Opens a new window with the desired webpage.
- [`showPreferencesForExtension(withIdentifier:completionHandler:)`](showpreferencesforextension(withidentifier_completionhandler_)~8576d7.md) — Launches Safari and opens the preferences panel for a Safari app extension.
