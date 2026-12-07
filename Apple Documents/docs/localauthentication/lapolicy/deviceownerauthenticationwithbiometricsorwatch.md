---
title: "deviceOwnerAuthenticationWithBiometricsOrWatch"
path: /documentation/localauthentication/lapolicy/deviceownerauthenticationwithbiometricsorwatch
url: https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthenticationwithbiometricsorwatch
kind: property
module: Local Authentication
platforms: "macOS 10.15+ (deprecated 15.0)"
---

# deviceOwnerAuthenticationWithBiometricsOrWatch

*Type Property*

User authentication with either biometry or Apple Watch.

**Availability:** macOS 10.15+ (deprecated 15.0)

```swift
static var deviceOwnerAuthenticationWithBiometricsOrWatch: LAPolicy { get }
```

## Discussion

You use the [`deviceOwnerAuthenticationWithBiometricsOrWatch`](deviceownerauthenticationwithbiometricsorwatch.md) policy when calling the [`evaluatePolicy(_:localizedReason:reply:)`](../lacontext/evaluatepolicy(__localizedreason_reply_)~b3f4d8.md) method to authenticate the user with either Apple Watch or biometrics. The authentication mechanisms run in parallel until one or the other succeeds, or until the user cancels the operation.

If the evaluation method can’t find a nearby, paired Apple Watch running watchOS 6 or later, this policy reverts to the behavior of the [`LAPolicy.deviceOwnerAuthenticationWithBiometrics`](deviceownerauthenticationwithbiometrics.md) policy. If biometry is unavailable, the policy behaves like the [`deviceOwnerAuthenticationWithWatch`](deviceownerauthenticationwithwatch.md) policy.

To allow the user to authenticate with either of these options or a password, use the [`LAPolicy.deviceOwnerAuthentication`](deviceownerauthentication.md) policy instead.

## See Also

### Policies

- [`LAPolicy.deviceOwnerAuthenticationWithBiometrics`](deviceownerauthenticationwithbiometrics.md) — User authentication with biometry.
- [`deviceOwnerAuthenticationWithWatch`](deviceownerauthenticationwithwatch.md) — User authentication with Apple Watch. *(deprecated)*
- [`LAPolicy.deviceOwnerAuthentication`](deviceownerauthentication.md) — User authentication with biometry, Apple Watch, or the device passcode.
- [`LAPolicy.deviceOwnerAuthenticationWithWristDetection`](deviceownerauthenticationwithwristdetection.md) — User authentication with wrist detection on watchOS.
