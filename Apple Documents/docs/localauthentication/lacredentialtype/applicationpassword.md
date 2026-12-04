---
title: "LACredentialType.applicationPassword"
path: /documentation/localauthentication/lacredentialtype/applicationpassword
url: https://developer.apple.com/documentation/localauthentication/lacredentialtype/applicationpassword
kind: case
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+"
---

# LACredentialType.applicationPassword

*Case*

Specifies that a password is provided by the application.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 3.0+

```swift
case applicationPassword
```

## Discussion

If not set, the user is prompted for their password when needed. When entered using the provided authentication dialog, the entered text is stored as UTF-8 encoded data.

## See Also

### Cases

- [`LACredentialType.smartCardPIN`](smartcardpin.md)
