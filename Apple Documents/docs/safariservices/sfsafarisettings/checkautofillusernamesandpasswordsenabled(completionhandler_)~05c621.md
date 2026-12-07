---
title: "checkAutoFillUserNamesAndPasswordsEnabled(completionHandler:)"
path: /documentation/safariservices/sfsafarisettings/checkautofillusernamesandpasswordsenabled(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafarisettings/checkautofillusernamesandpasswordsenabled(completionhandler:)
kind: method
module: Safari Services
platforms: "Mac Catalyst 27.0+, macOS 27.0+"
---

# checkAutoFillUserNamesAndPasswordsEnabled(completionHandler:)

*Type Method*

Query the value of the Safari settings toggle for AutoFill > User names and passwords

**Availability:** Mac Catalyst 27.0+, macOS 27.0+

```swift
class func checkAutoFillUserNamesAndPasswordsEnabled(completionHandler: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: Mac Catalyst, macOS*

```swift
class var isAutoFillUserNamesAndPasswordsEnabled: Bool { get async throws }
```
*Platforms: Mac Catalyst, macOS*

## Parameters

- `completionHandler`: The block the system calls after the operation complets, with a boolean parameter representing the toggle value.

  - **isEnabled**: A boolean value representing the current value of the toggle.
- **error**: An SFSafariSettingsError if any occurred. If non-nil, the value of `isEnabled`
