---
title: "allMechanisms"
path: /documentation/localauthentication/laenvironment/state-swift.class/allmechanisms
url: https://developer.apple.com/documentation/localauthentication/laenvironment/state-swift.class/allmechanisms
kind: property
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# allMechanisms

*Instance Property*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
var allMechanisms: [LAEnvironment.Mechanism] { get }
```

## Discussion

Information about all authentication mechanisms.

This property aggregates @c biometry, @c userPassword, @c companions and any future authentication mechanisms.
