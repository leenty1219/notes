---
title: "init(authorizationButtonType:authorizationButtonStyle:)"
path: /documentation/authenticationservices/asauthorizationappleidbutton/init(authorizationbuttontype:authorizationbuttonstyle:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidbutton/init(authorizationbuttontype:authorizationbuttonstyle:)
kind: init
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# init(authorizationButtonType:authorizationButtonStyle:)

*Initializer*

Creates a new Sign In with Apple authorization button with the given type and style.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
init(authorizationButtonType type: ASAuthorizationAppleIDButton.ButtonType, authorizationButtonStyle style: ASAuthorizationAppleIDButton.Style)
```

## Parameters

- `type`: The type of the button. Use one of the values from [`ASAuthorizationAppleIDButton.ButtonType`](buttontype.md).
- `style`: The style of the button. Use one of the values from [`ASAuthorizationAppleIDButton.Style`](style.md).

## See Also

### Initializers

- [`init(type:style:)`](init(type_style_)~3ed19a.md) — Creates a new Sign In with Apple authorization button with the given type and style.
