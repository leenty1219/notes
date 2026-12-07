---
title: "openCredentialProviderAppSettings(completionHandler:)"
path: /documentation/authenticationservices/assettingshelper/opencredentialproviderappsettings(completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/assettingshelper/opencredentialproviderappsettings(completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# openCredentialProviderAppSettings(completionHandler:)

*Type Method*

Open the Settings app and navigate to the AutoFill provider settings.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class func openCredentialProviderAppSettings(completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
class func openCredentialProviderAppSettings() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completionHandler`: An optional block that the system calls on completion.

## See Also

### Opening the Settings app

- [`openVerificationCodeAppSettings(completionHandler:)`](openverificationcodeappsettings(completionhandler_)~f76dff.md) — Open the Settings app and navigate to the verification code provider settings.
