---
title: "CFSocketSetDefaultNameRegistryPortNumber(_:)"
path: /documentation/corefoundation/cfsocketsetdefaultnameregistryportnumber(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketsetdefaultnameregistryportnumber(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketSetDefaultNameRegistryPortNumber(_:)

*Function*

Sets the default port number with which to connect to a CFSocket name server.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketSetDefaultNameRegistryPortNumber(_ port: UInt16)
```

## Parameters

- `port`: The port number to use to connect to the CFSocket name server.

## Discussion

If you do not provide a name server signature or leave out the socket address in the signature when calling one of the name registry functions, such as [`CFSocketRegisterSocketSignature(_:_:_:_:)`](cfsocketregistersocketsignature(________)~7cc255.md), `port` will be used for the connection.

## See Also

### Core Foundation Socket Name Server Utilities Miscellaneous Functions

- [`CFSocketCopyRegisteredSocketSignature(_:_:_:_:_:)`](cfsocketcopyregisteredsocketsignature(__________)~7d128b.md) — Returns a socket signature registered with a CFSocket name server.
- [`CFSocketCopyRegisteredValue(_:_:_:_:_:)`](cfsocketcopyregisteredvalue(__________)~acda54.md) — Returns a value registered with a CFSocket name server.
- [`CFSocketGetDefaultNameRegistryPortNumber()`](cfsocketgetdefaultnameregistryportnumber().md) — Returns the default port number with which to connect to a CFSocket name server.
- [`CFSocketRegisterSocketSignature(_:_:_:_:)`](cfsocketregistersocketsignature(________)~7cc255.md) — Registers a socket signature with a CFSocket name server.
- [`CFSocketRegisterValue(_:_:_:_:)`](cfsocketregistervalue(________)~09ab6d.md) — Registers a property-list value with a CFSocket name server.
- [`CFSocketUnregister(_:_:_:)`](cfsocketunregister(______)~985f1d.md) — Unregisters a value or socket signature with a CFSocket name server.
