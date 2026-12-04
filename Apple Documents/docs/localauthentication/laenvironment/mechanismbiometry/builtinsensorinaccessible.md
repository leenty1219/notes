---
title: "builtInSensorInaccessible"
path: /documentation/localauthentication/laenvironment/mechanismbiometry/builtinsensorinaccessible
url: https://developer.apple.com/documentation/localauthentication/laenvironment/mechanismbiometry/builtinsensorinaccessible
kind: property
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# builtInSensorInaccessible

*Instance Property*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
var builtInSensorInaccessible: Bool { get }
```

## Discussion

Whether the built in biometric sensor is inaccessible in the current configuration, preventing the use of biometry.

Currently, the only example of this is a Clamshell Mode on macOS. The user will be not able to use Touch ID if the MacBook lid is closed while connected to external monitor and keyboard, unless the external keyboard has Touch ID.
