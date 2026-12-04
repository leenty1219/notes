---
title: "LAPolicy.deviceOwnerAuthenticationWithCompanion"
path: /documentation/localauthentication/lapolicy/deviceownerauthenticationwithcompanion
url: https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthenticationwithcompanion
kind: case
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# LAPolicy.deviceOwnerAuthenticationWithCompanion

*Case*

Device owner will be authenticated by a companion device e.g. Watch, Mac, etc.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
case deviceOwnerAuthenticationWithCompanion
```

## Discussion

Companion authentication is required. If no nearby paired companion device can be found, LAErrorCompanionNotAvailable is returned.

```
        Users should follow instructions on the companion device to authenticate.
```
