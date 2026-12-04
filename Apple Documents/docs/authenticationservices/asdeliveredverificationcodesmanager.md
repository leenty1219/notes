---
title: "ASDeliveredVerificationCodesManager"
path: /documentation/authenticationservices/asdeliveredverificationcodesmanager
url: https://developer.apple.com/documentation/authenticationservices/asdeliveredverificationcodesmanager
kind: class
module: Authentication Services
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# ASDeliveredVerificationCodesManager

*Class*

This class allows interacting with one-time codes delivered to the system.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
class ASDeliveredVerificationCodesManager
```

## Overview

The codes may be delivered from many different sources, for example, email or SMS.

## Topics

### Structures

- [`ASDeliveredVerificationCodesManager.VerificationError`](asdeliveredverificationcodesmanager/verificationerror.md)

### Initializers

- [`init()`](asdeliveredverificationcodesmanager/init().md)

### Instance Methods

- [`consumeOneTimeCode(_:)`](asdeliveredverificationcodesmanager/consumeonetimecode(__)~7f1ef5.md) — Mark a one-time code as “consumed” by the current process.
- [`oneTimeCodes(preferredDuration:anchor:)`](asdeliveredverificationcodesmanager/onetimecodes(preferredduration_anchor_)-6x2k6~c17e48.md) — Stream one-time codes received by the system.
- [`oneTimeCodes(preferredDuration:anchor:)`](asdeliveredverificationcodesmanager/onetimecodes(preferredduration_anchor_)-tyrg~cda729.md) — Stream one-time codes received by the system.
