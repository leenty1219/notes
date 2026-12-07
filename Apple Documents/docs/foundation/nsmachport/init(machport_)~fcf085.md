---
title: "init(machPort:)"
path: /documentation/foundation/nsmachport/init(machport:)
url: https://developer.apple.com/documentation/foundation/nsmachport/init(machport:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(machPort:)

*Initializer*

Initializes a newly allocated `NSMachPort` object with a given Mach port.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(machPort: UInt32)
```

## Parameters

- `machPort`: The Mach port for the new port. This parameter should originally be of type mach_port_t.

## Return Value

Returns an initialized `NSMachPort` object that uses `machPort` to send or receive messages. The returned object might be different than the original receiver

## Discussion

Depending on the access rights for `machPort`, the new port may be able to only send messages. If a port with `machPort` already exists, this method deallocates the receiver, then retains and returns the existing port.

This method is the designated initializer for the `NSMachPort` class.

## See Also

### Creating and Initializing

- [`port(withMachPort:)`](port(withmachport_)~c03fea.md) — Creates and returns a port object configured with the given Mach port.
- [`port(withMachPort:options:)`](port(withmachport_options_)~08c036.md) — Creates and returns a port object configured with the specified options and the given Mach port.
- [`init(machPort:options:)`](init(machport_options_)~480c82.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port and the specified options.
