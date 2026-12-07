---
title: "NSXPCCoder"
path: /documentation/foundation/nsxpccoder
url: https://developer.apple.com/documentation/foundation/nsxpccoder
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCCoder

*Class*

A coder that encodes and decodes objects that your app sends over an XPC connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSXPCCoder
```

## Overview

If you want to perform custom encoding or decoding of [`Codable`](../swift/codable.md) objects that your app sends over an [`NSXPCConnection`](nsxpcconnection.md), use [`isKind(of:)`](../objectivec/nsobjectprotocol/iskind(of_)~e11286.md) to determine if the coder provided to your object is a kind of [`NSXPCCoder`](nsxpccoder.md).

## Topics

### Inspecting the Coder

- [`connection`](nsxpccoder/connection.md) — The connection currently performing encoding or decoding.
- [`userInfo`](nsxpccoder/userinfo.md) — An optional user information object associated with the coder.

### Encoding and Decoding

- [`encodeXPCObject(_:forKey:)`](nsxpccoder/encodexpcobject(__forkey_)~7d95ac.md) — Encodes an object to send over an XPC connection.
- [`decodeXPCObject(ofType:forKey:)`](nsxpccoder/decodexpcobject(oftype_forkey_)~840188.md) — Decodes an object and validates that its type matches the type a service provides over XPC.

## Relationships

### Inherits From

- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### XPC Client

- [`NSXPCProxyCreating`](nsxpcproxycreating.md) — Methods for creating new proxy objects.
- [`NSXPCConnection`](nsxpcconnection.md) — A bidirectional communication channel between two processes.
- [`NSXPCInterface`](nsxpcinterface.md) — An interface that may be sent to an exported object or remote object proxy.
