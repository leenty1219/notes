---
title: "port(withMachPort:)"
path: /documentation/foundation/nsmachport/port(withmachport:)
url: https://developer.apple.com/documentation/foundation/nsmachport/port(withmachport:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# port(withMachPort:)

*Type Method*

Creates and returns a port object configured with the given Mach port.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func port(withMachPort machPort: UInt32) -> Port
```

## Parameters

- `machPort`: The Mach port for the new port. This parameter should originally be of type mach_port_t.

## Return Value

An `NSMachPort` object that uses `machPort` to send or receive messages.

## Discussion

Creates the port object if necessary. Depending on the access rights associated with `machPort`, the new port object may be usable only for sending messages.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Creating and Initializing

- [`port(withMachPort:options:)`](port(withmachport_options_)~08c036.md) — Creates and returns a port object configured with the specified options and the given Mach port.
- [`init(machPort:)`](init(machport_)~fcf085.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port.
- [`init(machPort:options:)`](init(machport_options_)~480c82.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port and the specified options.
