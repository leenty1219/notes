---
title: "AVAssetWriterInputCaptionAdaptor"
path: /documentation/avfoundation/avassetwriterinputcaptionadaptor
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputcaptionadaptor
kind: class
module: AVFoundation
platforms: "iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)"
---

# AVAssetWriterInputCaptionAdaptor

*Class*

An object that appends captions to an asset writer input.

**Availability:** iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)

```swift
class AVAssetWriterInputCaptionAdaptor
```

## Topics

### Creating a caption adaptor

- [`init(assetWriterInput:)`](avassetwriterinputcaptionadaptor/init(assetwriterinput_)~7428fa.md) — Creates a new caption adaptor that writes to the specified asset writer input. *(deprecated)*

### Accessing the writer input

- [`assetWriterInput`](avassetwriterinputcaptionadaptor/assetwriterinput.md) — The associated asset writer input. *(deprecated)*

### Appending captions

- [`append(_:)`](avassetwriterinputcaptionadaptor/append(__)-910lp~130161.md) — Appends a caption to the writer input. *(deprecated)*
- [`append(_:)`](avassetwriterinputcaptionadaptor/append(__)-4ils8~259165.md) — Appends a caption group that the system writes to the output. *(deprecated)*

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

## See Also

### Reading and writing

- [`AVAssetReaderOutputCaptionAdaptor`](avassetreaderoutputcaptionadaptor.md) — An object that reads caption group objects from an asset track that contains timed text. *(deprecated)*
