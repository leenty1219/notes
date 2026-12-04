---
title: "init(type:style:)"
path: /documentation/authenticationservices/asauthorizationappleidbutton/init(type:style:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidbutton/init(type:style:)
kind: init
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# init(type:style:)

*Initializer*

Creates a new Sign In with Apple authorization button with the given type and style.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
convenience init(type: ASAuthorizationAppleIDButton.ButtonType, style: ASAuthorizationAppleIDButton.Style)
```

## Parameters

- `type`: The type of the button. Use one of the values from [`ASAuthorizationAppleIDButton.ButtonType`](buttontype.md).
- `style`: The style of the button. Use one of the values from [`ASAuthorizationAppleIDButton.Style`](style.md).

## See Also

### Initializers

- [`init(authorizationButtonType:authorizationButtonStyle:)`](init(authorizationbuttontype_authorizationbuttonstyle_)~acfe4d.md) — Creates a new Sign In with Apple authorization button with the given type and style.
