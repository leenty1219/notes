---
title: "CFFileDescriptorGetContext(_:_:)"
path: /documentation/corefoundation/cffiledescriptorgetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorgetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorGetContext(_:_:)

*Function*

Gets the context for a given CFFileDescriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorGetContext(_ f: CFFileDescriptor!, _ context: UnsafeMutablePointer<CFFileDescriptorContext>!)
```

## Parameters

- `f`: A CFFileDescriptor.
- `context`: Upon return, contains the context passed to `f` in [`CFFileDescriptorCreate(_:_:_:_:_:)`](cffiledescriptorcreate(__________)~6a8766.md).

## See Also

### Related Documentation

- [`CFFileDescriptorCreate(_:_:_:_:_:)`](cffiledescriptorcreate(__________)~6a8766.md) — Creates a new CFFileDescriptor.

### Getting Information About a File Descriptor

- [`CFFileDescriptorGetNativeDescriptor(_:)`](cffiledescriptorgetnativedescriptor(__)~88a6cd.md) — Returns the native file descriptor for a given CFFileDescriptor.
- [`CFFileDescriptorIsValid(_:)`](cffiledescriptorisvalid(__)~b67e00.md) — Returns a Boolean value that indicates whether the native file descriptor for a given CFFileDescriptor is valid.
