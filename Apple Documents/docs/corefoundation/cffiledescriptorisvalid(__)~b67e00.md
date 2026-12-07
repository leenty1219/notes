---
title: "CFFileDescriptorIsValid(_:)"
path: /documentation/corefoundation/cffiledescriptorisvalid(_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorisvalid(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorIsValid(_:)

*Function*

Returns a Boolean value that indicates whether the native file descriptor for a given CFFileDescriptor is valid.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorIsValid(_ f: CFFileDescriptor!) -> Bool
```

## Parameters

- `f`: A CFFileDescriptor.

## Return Value

`true` if the native file descriptor for `f` is valid, otherwise `false`.

## See Also

### Related Documentation

- [`CFFileDescriptorInvalidate(_:)`](cffiledescriptorinvalidate(__)~210b39.md) — Invalidates a CFFileDescriptor object.

### Getting Information About a File Descriptor

- [`CFFileDescriptorGetNativeDescriptor(_:)`](cffiledescriptorgetnativedescriptor(__)~88a6cd.md) — Returns the native file descriptor for a given CFFileDescriptor.
- [`CFFileDescriptorGetContext(_:_:)`](cffiledescriptorgetcontext(____)~a69e34.md) — Gets the context for a given CFFileDescriptor.
