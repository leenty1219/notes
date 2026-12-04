---
title: "getStateOfSafariExtension(withIdentifier:completionHandler:)"
path: /documentation/safariservices/sfsafariextensionmanager/getstateofsafariextension(withidentifier:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionmanager/getstateofsafariextension(withidentifier:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# getStateOfSafariExtension(withIdentifier:completionHandler:)

*Type Method*

Returns the current state of a Safari extension.

**Availability:** macOS 10.12+

```swift
class func getStateOfSafariExtension(withIdentifier identifier: String, completionHandler: @escaping @MainActor @Sendable (SFSafariExtensionState?, (any Error)?) -> Void)
```
*Platforms: macOS*

```swift
class func stateOfSafariExtension(withIdentifier identifier: String) async throws -> SFSafariExtensionState
```
*Platforms: macOS*

## Parameters

- `identifier`: The bundle identifier for the Safari extension to check.
- `completionHandler`: The completion handler the system calls with either the extension’s state or an error.

  - **state**: An object that describes the current state of the Safari extension, or `nil` if the system can’t find the extension.
- **error**: An error object indicating the reason for the failure, or `nil` if no failure occurs.

## Discussion

Use this method to check on the state of one of the Safari app or web extensions embedded inside your app.

## See Also

### Checking on the state of an extension

- [`getStateOfExtension(withIdentifier:completionHandler:)`](getstateofextension(withidentifier_completionhandler_)~0000f2.md) — Returns the current state of a Safari web extension.
