---
title: "showPreferencesForExtension(withIdentifier:completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/showpreferencesforextension(withidentifier:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/showpreferencesforextension(withidentifier:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# showPreferencesForExtension(withIdentifier:completionHandler:)

*Type Method*

Launches Safari and opens the preferences panel for a Safari app extension.

**Availability:** macOS 10.12+

```swift
class func showPreferencesForExtension(withIdentifier identifier: String, completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: macOS*

```swift
class func showPreferencesForExtension(withIdentifier identifier: String) async throws
```
*Platforms: macOS*

## Parameters

- `identifier`: The identifier for a Safari app extension in your app bundle.
- `completionHandler`: A completion handler called after the operation completes. The completion handler takes the following parameter:

  - **error**: If an error occurred, this parameter describes the error. If the operation succeeded, this parameter holds `nil`.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func showPreferencesForExtension(withIdentifier identifier: String) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Working with Windows

- [`getActiveWindow(completionHandler:)`](getactivewindow(completionhandler_)~d2f1e8.md) — Calls the completion handler with the active browser window.
- [`openWindow(with:completionHandler:)`](openwindow(with_completionhandler_)~7d4165.md) — Opens a new window with the desired webpage.
