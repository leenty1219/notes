---
title: "biometryType"
path: /documentation/localauthentication/lacontext/biometrytype
url: https://developer.apple.com/documentation/localauthentication/lacontext/biometrytype
kind: property
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.2+, visionOS 1.0+, watchOS 11.0+"
---

# biometryType

*Instance Property*

The type of biometric authentication supported by the device.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.2+, visionOS 1.0+, watchOS 11.0+

```swift
var biometryType: LABiometryType { get }
```

## Discussion

Use the value of this property to ensure that any authentication-related user prompts you create match the biometric capabilities of the device. For example, if the value of this property is [`LABiometryType.faceID`](../labiometrytype/faceid.md), don’t refer to Touch ID in an authentication prompt.

This property is set only after you call the [`canEvaluatePolicy(_:error:)`](canevaluatepolicy(__error_)~17006b.md) method, and is set no matter what the call returns. The default value is [`LABiometryType.none`](../labiometrytype/none.md).

## See Also

### Checking availability

- [`canEvaluatePolicy(_:error:)`](canevaluatepolicy(__error_)~17006b.md) — Assesses whether authentication can proceed for a given policy.
- [`LAPolicy`](../lapolicy.md) — The set of available local authentication policies.
- [`LABiometryType`](../labiometrytype.md) — The set of available biometric authentication types.
