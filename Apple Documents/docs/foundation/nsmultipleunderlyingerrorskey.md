---
title: "NSMultipleUnderlyingErrorsKey"
path: /documentation/foundation/nsmultipleunderlyingerrorskey
url: https://developer.apple.com/documentation/foundation/nsmultipleunderlyingerrorskey
kind: var
module: Foundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# NSMultipleUnderlyingErrorsKey

*Global Variable*

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
let NSMultipleUnderlyingErrorsKey: String
```

## See Also

### Constants

- [`NSURLErrorKey`](nsurlerrorkey.md) — The corresponding value is an `NSURL` object.
- [`NSFilePathErrorKey`](nsfilepatherrorkey.md) — Contains the file path of the error.
- [`NSHelpAnchorErrorKey`](nshelpanchorerrorkey.md) — The corresponding value is an `NSString` containing the localized help corresponding to the help button. See [`helpAnchor`](nserror/helpanchor.md) for more information.
- [`NSLocalizedDescriptionKey`](nslocalizeddescriptionkey.md) — The corresponding value is a localized string representation of the error that, if present, will be returned by [`localizedDescription`](nserror/localizeddescription.md).
- [`NSLocalizedFailureErrorKey`](nslocalizedfailureerrorkey.md)
- [`NSLocalizedFailureReasonErrorKey`](nslocalizedfailurereasonerrorkey.md) — The corresponding value is a localized string representation containing the reason for the failure that, if present, will be returned by [`localizedFailureReason`](nserror/localizedfailurereason.md).
- [`NSLocalizedRecoveryOptionsErrorKey`](nslocalizedrecoveryoptionserrorkey.md) — The corresponding value is an array containing the localized titles of buttons appropriate for displaying in an alert panel.
- [`NSLocalizedRecoverySuggestionErrorKey`](nslocalizedrecoverysuggestionerrorkey.md) — The corresponding value is a string containing the localized recovery suggestion for the error.
- [`NSRecoveryAttempterErrorKey`](nsrecoveryattemptererrorkey.md) — The corresponding value is an object that conforms to the NSErrorRecoveryAttempting informal protocol.
- [`NSStringEncodingErrorKey`](nsstringencodingerrorkey.md) — The corresponding value is an `NSNumber` object containing the `NSStringEncoding` value.
- [`NSUnderlyingErrorKey`](nsunderlyingerrorkey.md) — The corresponding value is an error that was encountered in an underlying implementation and caused the error that the receiver represents to occur.
- [`NSDebugDescriptionErrorKey`](nsdebugdescriptionerrorkey.md)
