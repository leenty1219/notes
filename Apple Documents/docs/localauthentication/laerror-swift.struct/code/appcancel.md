---
title: "LAError.Code.appCancel"
path: /documentation/localauthentication/laerror-swift.struct/code/appcancel
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/appcancel
kind: case
module: Local Authentication
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# LAError.Code.appCancel

*Case*

The app canceled authentication.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
case appCancel
```

## Discussion

You receive this error if you call the [`invalidate()`](../../lacontext/invalidate().md) method while authentication is in process.

## See Also

### Cancellation

- [`LAError.Code.systemCancel`](systemcancel.md) — The system canceled authentication.
- [`LAError.Code.userCancel`](usercancel.md) — The user tapped the cancel button in the authentication dialog.
