---
title: "IP"
path: /documentation/network/ip
url: https://developer.apple.com/documentation/network/ip
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# IP

*Structure*

The system definition of the Internet Protocol (IP).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct IP
```

## Overview

Can be used to insert IP into a protocol stack.

> **Note**
>
> Specifying IP is optional, and need only be included in a protocol stack when configuring IP options.

## Topics

### Initializers

- [`init()`](ip/init().md)

### Instance Methods

- [`fragmentationDisabled(_:)`](ip/fragmentationdisabled(__)~f7d665.md) — Configure IP to disable fragmentation on outgoing packets.
- [`hopLimit(_:)`](ip/hoplimit(__)~c857c3.md) — Configure the IP hop limit.
- [`localAddressPreference(_:)`](ip/localaddresspreference(__)~5da056.md)
- [`minimumMTU(_:)`](ip/minimummtu(__)~861111.md) — Configure IP to use the minimum MTU value.
- [`multicastLoopbackDisabled(_:)`](ip/multicastloopbackdisabled(__)~5c820e.md) — Specify if multicast packets should be looped back for local delivery.
- [`receiveTimeCalculated(_:)`](ip/receivetimecalculated(__)~d5e932.md) — Configure IP to calculate receive time for inbound packets.
- [`version(_:)`](ip/version(__)~a552c7.md)

## Relationships

### Conforms To

- [`NetworkProtocolOptions`](networkprotocoloptions.md)
