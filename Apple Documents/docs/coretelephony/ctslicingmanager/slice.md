---
title: "CTSlicingManager.Slice"
path: /documentation/coretelephony/ctslicingmanager/slice
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/slice
kind: struct
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# CTSlicingManager.Slice

*Structure*

Information about an active network slice.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
struct Slice
```

## Overview

A `Slice` represents an active network slice configuration, including the app category it serves, the traffic class it uses, and the network interface handling the traffic.

Use the [`activeSlices`](activeslices.md) property to retrieve information about currently active slices on the device.

## Topics

### Representing slice properties

- [`appCategory`](slice/appcategory.md) — An application category associated with this network slice.
- [`trafficClass`](slice/trafficclass.md) — A traffic class that routes traffic through this network slice.
- [`networkInterfaceName`](slice/networkinterfacename.md) — A network interface name associated with the slice.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
