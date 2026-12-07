---
title: "CTTelephonyNetworkInfo.RadioAccessTechnologyDidChangeMessage"
path: /documentation/coretelephony/cttelephonynetworkinfo/radioaccesstechnologydidchangemessage
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/radioaccesstechnologydidchangemessage
kind: struct
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTTelephonyNetworkInfo.RadioAccessTechnologyDidChangeMessage

*Structure*

A message that posts when the radio access technology changes for one of the services.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
struct RadioAccessTechnologyDidChangeMessage
```

## Overview

Use the [`serviceIdentifier`](radioaccesstechnologydidchangemessage/serviceidentifier.md) property  as the key in [`serviceCurrentRadioAccessTechnology`](servicecurrentradioaccesstechnology.md) to get the value of the new radio access technology for the service.

## Topics

### Instance Properties

- [`serviceIdentifier`](radioaccesstechnologydidchangemessage/serviceidentifier.md) — The service identifier for which the radio access technology changed.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
