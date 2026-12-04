---
title: "LAError.Code.notInteractive"
path: /documentation/localauthentication/laerror-swift.struct/code/notinteractive
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/notinteractive
kind: case
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAError.Code.notInteractive

*Case*

Displaying the required authentication user interface is forbidden.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
case notInteractive
```

## Discussion

Permit the display of the authentication UI by setting the [`interactionNotAllowed`](../../lacontext/interactionnotallowed.md) property to [`false`](../../../swift/false.md).

## See Also

### Other errors

- [`LAError.Code.authenticationFailed`](authenticationfailed.md) — The user failed to provide valid credentials.
- [`LAError.Code.invalidContext`](invalidcontext.md) — The context was previously invalidated.
- [`LAError.Code.invalidDimensions`](invaliddimensions.md)
- [`LAError.Code.passcodeNotSet`](passcodenotset.md) — A passcode isn’t set on the device.
- [`LAError.Code.userFallback`](userfallback.md) — The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.
- [`LAError.Code.watchNotAvailable`](watchnotavailable.md) — An attempt to authenticate with Apple Watch failed. *(deprecated)*
