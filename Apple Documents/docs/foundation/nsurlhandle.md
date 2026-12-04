---
title: "NSURLHandle"
path: /documentation/foundation/nsurlhandle
url: https://developer.apple.com/documentation/foundation/nsurlhandle
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSURLHandle

*Class*

An object that accesses and manages resource data indicated by a URL.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSURLHandle
```

## Overview

> **Important**
>
>  [`NSURLHandle`](nsurlhandle.md) is deprecated in macOS 10.4 and later. Use [`URLSession`](urlsession.md) instead.

A single [`NSURLHandle`](nsurlhandle.md) can service multiple equivalent [`NSURL`](nsurl.md) objects, but only if these URLs map to the same resource.

### Overview

Cocoa provides private concrete subclasses to handle HTTP and file URL schemes. If you want to implement support for additional URL schemes, you would do so by creating a subclass of `NSURLHandle`. You can use `NSURL` and `NSURLHandle` to download from FTP sites without subclassing.

## Topics

### Loading resource data

- [`NSURLHandle.Status`](nsurlhandle/status-swift.enum.md) — These following constants are defined by `NSURLHandle` and are returned by [`status`](nsurlhandle/status-c.method.md).

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
