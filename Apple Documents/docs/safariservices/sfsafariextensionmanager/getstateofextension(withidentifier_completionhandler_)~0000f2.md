---
title: "getStateOfExtension(withIdentifier:completionHandler:)"
path: /documentation/safariservices/sfsafariextensionmanager/getstateofextension(withidentifier:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionmanager/getstateofextension(withidentifier:completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# getStateOfExtension(withIdentifier:completionHandler:)

*Type Method*

Returns the current state of a Safari web extension.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
class func getStateOfExtension(withIdentifier identifier: String, completionHandler: @escaping @Sendable (SFSafariExtensionState?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
class func stateOfExtension(withIdentifier identifier: String) async throws -> SFSafariExtensionState
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `identifier`: The bundle identifier for the Safari web extension to check.
- `completionHandler`: The completion handler the system calls with either the extension’s state or an error.

  - **state**: An object that describes the current state of the Safari web extension, or `nil` if the system can’t find the extension.
- **error**: An error object indicating the reason for the failure, or `nil` if no failure occurs.

## Discussion

Use this method to check on the state of a Safari web extension embedded inside your app.

## See Also

### Checking on the state of an extension

- [`getStateOfSafariExtension(withIdentifier:completionHandler:)`](getstateofsafariextension(withidentifier_completionhandler_)~3b33f9.md) — Returns the current state of a Safari extension.
