---
title: "CFSocketCallBackType"
path: /documentation/corefoundation/cfsocketcallbacktype
url: https://developer.apple.com/documentation/corefoundation/cfsocketcallbacktype
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketCallBackType

*Structure*

Types of socket activity that can cause the callback function of a CFSocket object to be called.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSocketCallBackType
```

## Overview

The callback types for which a callback is made is determined when the CFSocket object is created, such as with [`CFSocketCreate(_:_:_:_:_:_:_:)`](cfsocketcreate(______________)~12043e.md), or later with [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) and [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md).

The `kCFSocketReadCallBack`, `kCFSocketAcceptCallBack`, and `kCFSocketDataCallBack` callbacks are mutually exclusive.

### Version-Notes

`kCFSocketWriteCallBack` is available in macOS 10.2 and later.

## Topics

### Constants

- [`readCallBack`](cfsocketcallbacktype/readcallback.md) — The callback is called when data is available to be read or a new connection is waiting to be accepted. The data is not automatically read; the callback must read the data itself.
- [`acceptCallBack`](cfsocketcallbacktype/acceptcallback.md) — New connections will be automatically accepted and the callback is called with the data argument being a pointer to a [`CFSocketNativeHandle`](cfsocketnativehandle.md) of the child socket. This callback is usable only with listening sock...
- [`dataCallBack`](cfsocketcallbacktype/datacallback.md) — Incoming data will be read in chunks in the background and the callback is called with the data argument being a CFData object containing the read data.
- [`connectCallBack`](cfsocketcallbacktype/connectcallback.md)
- [`writeCallBack`](cfsocketcallbacktype/writecallback.md) — The callback is called when the socket is writable. This callback type may be useful when large amounts of data are being sent rapidly over the socket and you want a notification when there is space in the kernel buffers for more data.

### Initializers

- [`init(rawValue:)`](cfsocketcallbacktype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [CFSocket Flags](1560944-cfsocket-flags.md) — Flags that can be set on a CFSocket object to control its behavior.
- [`CFSocketError`](cfsocketerror.md) — Error codes for many CFSocket functions.
