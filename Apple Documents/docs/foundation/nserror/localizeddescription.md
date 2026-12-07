---
title: "localizedDescription"
path: /documentation/foundation/nserror/localizeddescription
url: https://developer.apple.com/documentation/foundation/nserror/localizeddescription
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedDescription

*Instance Property*

A string containing the localized description of the error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var localizedDescription: String { get }
```

## Discussion

The object in the user info dictionary for the key [`NSLocalizedDescriptionKey`](../nslocalizeddescriptionkey.md). If the user info dictionary doesn’t contain a value for [`NSLocalizedDescriptionKey`](../nslocalizeddescriptionkey.md), a default string is constructed from the domain and code.

## See Also

### Related Documentation

- [`domain`](domain.md) — A string containing the error domain.
- [`code`](code.md) — The error code.
- [`userInfo`](userinfo.md) — The user info dictionary.

### Getting a Localized Error Description

- [`localizedRecoveryOptions`](localizedrecoveryoptions.md) — An array containing the localized titles of buttons appropriate for displaying in an alert panel.
- [`localizedRecoverySuggestion`](localizedrecoverysuggestion.md) — A string containing the localized recovery suggestion for the error.
- [`localizedFailureReason`](localizedfailurereason.md) — A string containing the localized explanation of the reason for the error.
