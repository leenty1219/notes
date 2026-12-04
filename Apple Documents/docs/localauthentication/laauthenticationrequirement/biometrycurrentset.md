---
title: "biometryCurrentSet"
path: /documentation/localauthentication/laauthenticationrequirement/biometrycurrentset
url: https://developer.apple.com/documentation/localauthentication/laauthenticationrequirement/biometrycurrentset
kind: property
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# biometryCurrentSet

*Type Property*

The requirement that requires user authentication with the current set of biometrics.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class var biometryCurrentSet: LAAuthenticationRequirement { get }
```

## Discussion

Authorizations with this requirement fail when:

- Biometrics aren’t available on the current device.
- There aren’t any enrolled biometrics on the current device.
- There’s a change in enrolled biometrics on the current device. For example, adding a new finger to Touch ID changes the set of enrolled biometrics.

## See Also

### Specifying authentication requirements

- [`default`](default.md) — The requirement that requires user authentication.
- [`biometry`](biometry.md) — The requirement that requires biometric authentication.
- [`biometry(fallback:)`](biometry(fallback_)~f6b82d.md) — Creates a requirement that requires biometric authentication or a fallback requirement that you specify.
