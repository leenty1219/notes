---
title: "LAError.Code.userFallback"
path: /documentation/localauthentication/laerror-swift.struct/code/userfallback
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/userfallback
kind: case
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAError.Code.userFallback

*Case*

The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
case userFallback
```

## See Also

### Other errors

- [`LAError.Code.authenticationFailed`](authenticationfailed.md) — The user failed to provide valid credentials.
- [`LAError.Code.invalidContext`](invalidcontext.md) — The context was previously invalidated.
- [`LAError.Code.invalidDimensions`](invaliddimensions.md)
- [`LAError.Code.notInteractive`](notinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`LAError.Code.passcodeNotSet`](passcodenotset.md) — A passcode isn’t set on the device.
- [`LAError.Code.watchNotAvailable`](watchnotavailable.md) — An attempt to authenticate with Apple Watch failed. *(deprecated)*
