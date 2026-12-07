---
title: "userPassword"
path: /documentation/localauthentication/laenvironment/state-swift.class/userpassword
url: https://developer.apple.com/documentation/localauthentication/laenvironment/state-swift.class/userpassword
kind: property
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# userPassword

*Instance Property*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
var userPassword: LAEnvironment.MechanismUserPassword? { get }
```

## Discussion

Information about local user password (on macOS) or passcode (on embedded platforms).

@c nil if user password or passcode is not supported by this device.
