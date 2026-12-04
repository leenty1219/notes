---
title: "CFFileDescriptorInvalidate(_:)"
path: /documentation/corefoundation/cffiledescriptorinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorInvalidate(_:)

*Function*

Invalidates a CFFileDescriptor object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorInvalidate(_ f: CFFileDescriptor!)
```

## Parameters

- `f`: A CFFileDescriptor.

## Discussion

Once invalidated, the CFFileDescriptor object will no longer be read from or written to at the Core Fundation level.

If you passed `true` for the `closeOnInvalidate` parameter when you called [`CFFileDescriptorCreate(_:_:_:_:_:)`](cffiledescriptorcreate(__________)~6a8766.md), this function also closes the underlying file descriptor. If you passed `false`, you must close the descriptor yourself *after* invalidating the CFFileDescriptor object.

> **Important**
>
>  You must invalidate the CFFileDescriptor before closing the underlying file descriptor.

## See Also

### Related Documentation

- [`CFFileDescriptorGetNativeDescriptor(_:)`](cffiledescriptorgetnativedescriptor(__)~88a6cd.md) — Returns the native file descriptor for a given CFFileDescriptor.
- [`CFFileDescriptorIsValid(_:)`](cffiledescriptorisvalid(__)~b67e00.md) — Returns a Boolean value that indicates whether the native file descriptor for a given CFFileDescriptor is valid.
