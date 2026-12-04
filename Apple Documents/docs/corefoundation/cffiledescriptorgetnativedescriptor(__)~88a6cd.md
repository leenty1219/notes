---
title: "CFFileDescriptorGetNativeDescriptor(_:)"
path: /documentation/corefoundation/cffiledescriptorgetnativedescriptor(_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorgetnativedescriptor(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorGetNativeDescriptor(_:)

*Function*

Returns the native file descriptor for a given CFFileDescriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorGetNativeDescriptor(_ f: CFFileDescriptor!) -> CFFileDescriptorNativeDescriptor
```

## Parameters

- `f`: A CFFileDescriptor.

## Return Value

The native file descriptor for `f`.

## See Also

### Related Documentation

- [`CFFileDescriptorInvalidate(_:)`](cffiledescriptorinvalidate(__)~210b39.md) — Invalidates a CFFileDescriptor object.

### Getting Information About a File Descriptor

- [`CFFileDescriptorIsValid(_:)`](cffiledescriptorisvalid(__)~b67e00.md) — Returns a Boolean value that indicates whether the native file descriptor for a given CFFileDescriptor is valid.
- [`CFFileDescriptorGetContext(_:_:)`](cffiledescriptorgetcontext(____)~a69e34.md) — Gets the context for a given CFFileDescriptor.
