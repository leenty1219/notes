---
title: "init(machPort:options:)"
path: /documentation/foundation/nsmachport/init(machport:options:)
url: https://developer.apple.com/documentation/foundation/nsmachport/init(machport:options:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(machPort:options:)

*Initializer*

Initializes a newly allocated `NSMachPort` object with a given Mach port and the specified options.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(machPort: UInt32, options f: NSMachPort.Options = [])
```

## Parameters

- `machPort`: The Mach port for the new port. This parameter should originally be of type mach_port_t.
- `f`: Specifies options for what to do with the underlying port rights when the `NSMachPort` object is invalidated or destroyed. For a list of constants, see `Mach Port Rights`.

## Return Value

Returns an initialized `NSMachPort` object that uses `machPort` to send or receive messages. The returned object might be different than the original receiver

## Discussion

Depending on the access rights for `machPort`, the new port may be able to only send messages. If a port with `machPort` already exists, this method deallocates the receiver, then retains and returns the existing port.

## See Also

### Creating and Initializing

- [`port(withMachPort:)`](port(withmachport_)~c03fea.md) — Creates and returns a port object configured with the given Mach port.
- [`port(withMachPort:options:)`](port(withmachport_options_)~08c036.md) — Creates and returns a port object configured with the specified options and the given Mach port.
- [`init(machPort:)`](init(machport_)~fcf085.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port.
