---
title: "NSRecoveryAttempterErrorKey"
path: /documentation/foundation/nsrecoveryattemptererrorkey
url: https://developer.apple.com/documentation/foundation/nsrecoveryattemptererrorkey
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRecoveryAttempterErrorKey

*Global Variable*

The corresponding value is an object that conforms to the NSErrorRecoveryAttempting informal protocol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSRecoveryAttempterErrorKey: String
```

## Discussion

The recovery attempter must be an object that can correctly interpret an index into the array returned by [`recoveryAttempter`](nserror/recoveryattempter.md).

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
- [`NSStringEncodingErrorKey`](nsstringencodingerrorkey.md) — The corresponding value is an `NSNumber` object containing the `NSStringEncoding` value.
- [`NSUnderlyingErrorKey`](nsunderlyingerrorkey.md) — The corresponding value is an error that was encountered in an underlying implementation and caused the error that the receiver represents to occur.
- [`NSDebugDescriptionErrorKey`](nsdebugdescriptionerrorkey.md)
- [`NSMultipleUnderlyingErrorsKey`](nsmultipleunderlyingerrorskey.md)
