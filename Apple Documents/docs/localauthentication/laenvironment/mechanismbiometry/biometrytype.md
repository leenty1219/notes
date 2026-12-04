---
title: "biometryType"
path: /documentation/localauthentication/laenvironment/mechanismbiometry/biometrytype
url: https://developer.apple.com/documentation/localauthentication/laenvironment/mechanismbiometry/biometrytype
kind: property
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# biometryType

*Instance Property*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
var biometryType: LABiometryType { get }
```

## Discussion

Type of biometry supported by the device.

This property does not indicate whether biometry is available or not. It always reads the type of biometry supported by device hardware. You should check @c isUsable property to see if it is available for use.
