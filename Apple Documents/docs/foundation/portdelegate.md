---
title: "PortDelegate"
path: /documentation/foundation/portdelegate
url: https://developer.apple.com/documentation/foundation/portdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PortDelegate

*Protocol*

An interface for handling incoming messages.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol PortDelegate : NSObjectProtocol
```

## Overview

The [`PortDelegate`](portdelegate.md) protocol defines the optional methods implemented by delegates of [`Port`](port.md) objects.

## Topics

### Handling Port Messages

- [`handle(_:)`](portdelegate/handle(__)~87a948.md) — Processes a given incoming message on the port.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
