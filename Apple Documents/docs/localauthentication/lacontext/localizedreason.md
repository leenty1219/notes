---
title: "localizedReason"
path: /documentation/localauthentication/lacontext/localizedreason
url: https://developer.apple.com/documentation/localauthentication/lacontext/localizedreason
kind: property
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# localizedReason

*Instance Property*

The localized explanation for authentication shown in the dialog presented to the user.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var localizedReason: String { get set }
```

## Discussion

This property is overwritten if an authentication reason is provided in [`evaluatePolicy(_:localizedReason:reply:)`](evaluatepolicy(__localizedreason_reply_)~b3f4d8.md).

The localized string you present to the user should provide a clear reason for why you are requesting they authenticate themselves, and what action you will be taking based on that authentication. This string should be provided in the user’s current language and should be short and clear. It should not contain the app name, because that appears elsewhere in the authentication dialog. In macOS this appears in the dialog title, and in iOS this appears in the dialog subtitle.

## See Also

### Customizing authentication prompts

- [`localizedFallbackTitle`](localizedfallbacktitle.md) — The localized title for the fallback button in the dialog presented to the user during authentication.
- [`localizedCancelTitle`](localizedcanceltitle.md) — The localized title for the cancel button in the dialog presented to the user during authentication.
