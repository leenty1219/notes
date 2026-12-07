---
title: "localizedRecoveryOptions"
path: /documentation/foundation/nserror/localizedrecoveryoptions
url: https://developer.apple.com/documentation/foundation/nserror/localizedrecoveryoptions
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedRecoveryOptions

*Instance Property*

An array containing the localized titles of buttons appropriate for displaying in an alert panel.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var localizedRecoveryOptions: [String]? { get }
```

## Discussion

The object in the user info dictionary for the key [`NSLocalizedRecoveryOptionsErrorKey`](../nslocalizedrecoveryoptionserrorkey.md). If the user info dictionary doesn’t contain a value for [`NSLocalizedRecoveryOptionsErrorKey`](../nslocalizedrecoveryoptionserrorkey.md), this property is `nil`.

The first string is the title of the right-most and default button, the second the one to the left of that, and so on. The recovery options should be appropriate for the  [`localizedRecoverySuggestion`](localizedrecoverysuggestion.md) property. If the user info dictionary doesn’t contain a value for [`NSLocalizedRecoveryOptionsErrorKey`](../nslocalizedrecoveryoptionserrorkey.md), only an OK button is displayed.

## See Also

### Getting a Localized Error Description

- [`localizedDescription`](localizeddescription.md) — A string containing the localized description of the error.
- [`localizedRecoverySuggestion`](localizedrecoverysuggestion.md) — A string containing the localized recovery suggestion for the error.
- [`localizedFailureReason`](localizedfailurereason.md) — A string containing the localized explanation of the reason for the error.
