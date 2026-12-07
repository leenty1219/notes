---
title: "CFSocketRegisterSocketSignature(_:_:_:_:)"
path: /documentation/corefoundation/cfsocketregistersocketsignature(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketregistersocketsignature(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketRegisterSocketSignature(_:_:_:_:)

*Function*

Registers a socket signature with a CFSocket name server.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketRegisterSocketSignature(_ nameServerSignature: UnsafePointer<CFSocketSignature>!, _ timeout: CFTimeInterval, _ name: CFString!, _ signature: UnsafePointer<CFSocketSignature>!) -> CFSocketError
```

## Parameters

- `nameServerSignature`: The socket signature for the name server. If `NULL`, this function contacts the default server, which is assumed to be a local process using TCP/IP to listen on the port number returned from [`CFSocketGetDefaultNameRegistryPortNumber()`](cfsocketgetdefaultnameregistryportnumber().md). If `nameServerSignature` is incomplete, the missing values are replaced with the default server’s values, if appropriate.
- `timeout`: The time to wait for the server to accept a connection and to reply to the registration request.
- `name`: The name with which to register `signature`.
- `signature`: The socket signature to register.

## Return Value

An error code indicating success or failure.

## Discussion

Once a socket signature is registered, other processes can retrieve it with [`CFSocketCopyRegisteredSocketSignature(_:_:_:_:_:)`](cfsocketcopyregisteredsocketsignature(__________)~7d128b.md) and then open a connection to your socket using [`CFSocketCreateConnectedToSocketSignature(_:_:_:_:_:_:)`](cfsocketcreateconnectedtosocketsignature(____________)~5d374a.md).

To remove a registered socket signature from the name server, use [`CFSocketUnregister(_:_:_:)`](cfsocketunregister(______)~985f1d.md).

## See Also

### Core Foundation Socket Name Server Utilities Miscellaneous Functions

- [`CFSocketCopyRegisteredSocketSignature(_:_:_:_:_:)`](cfsocketcopyregisteredsocketsignature(__________)~7d128b.md) — Returns a socket signature registered with a CFSocket name server.
- [`CFSocketCopyRegisteredValue(_:_:_:_:_:)`](cfsocketcopyregisteredvalue(__________)~acda54.md) — Returns a value registered with a CFSocket name server.
- [`CFSocketGetDefaultNameRegistryPortNumber()`](cfsocketgetdefaultnameregistryportnumber().md) — Returns the default port number with which to connect to a CFSocket name server.
- [`CFSocketRegisterValue(_:_:_:_:)`](cfsocketregistervalue(________)~09ab6d.md) — Registers a property-list value with a CFSocket name server.
- [`CFSocketSetDefaultNameRegistryPortNumber(_:)`](cfsocketsetdefaultnameregistryportnumber(__)~2d0efe.md) — Sets the default port number with which to connect to a CFSocket name server.
- [`CFSocketUnregister(_:_:_:)`](cfsocketunregister(______)~985f1d.md) — Unregisters a value or socket signature with a CFSocket name server.
