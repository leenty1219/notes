---
title: "checkValidity(ofToken:completionHandler:)"
path: /documentation/coretelephony/ctcellularplanstatus/checkvalidity(oftoken:completionhandler:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatus/checkvalidity(oftoken:completionhandler:)
kind: method
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# checkValidity(ofToken:completionHandler:)

*Type Method*

Checks the validity of the ICCID associated with the token.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class func checkValidity(ofToken token: String, completionHandler: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func checkValidity(ofToken token: String) async throws -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `token`: The token to validate.
- `completionHandler`: A closure the framework calls with a Boolean indicating whether the ICCID is present and turned on, and any error that occurs.

## Discussion

The `isValid` parameter in the completion handler is `true` when the ICCID associated with the token is present and turned on.
