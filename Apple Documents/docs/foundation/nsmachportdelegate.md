---
title: "NSMachPortDelegate"
path: /documentation/foundation/nsmachportdelegate
url: https://developer.apple.com/documentation/foundation/nsmachportdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMachPortDelegate

*Protocol*

An interface for handling incoming Mach messages.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSMachPortDelegate : PortDelegate
```

## Overview

Delegates of [`NSMachPort`](nsmachport.md) objects optionally adopt this protocol.

## Topics

### Handling Mach messages

- [`handleMachMessage(_:)`](nsmachportdelegate/handlemachmessage(__)~bbd615.md) — Process an incoming Mach message.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.

## See Also

### Legacy

- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
