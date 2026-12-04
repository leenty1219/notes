---
title: "AVAssetReaderOutputCaptionAdaptor"
path: /documentation/avfoundation/avassetreaderoutputcaptionadaptor
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputcaptionadaptor
kind: class
module: AVFoundation
platforms: "iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)"
---

# AVAssetReaderOutputCaptionAdaptor

*Class*

An object that reads caption group objects from an asset track that contains timed text.

**Availability:** iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)

```swift
class AVAssetReaderOutputCaptionAdaptor
```

## Topics

### Creating a caption adaptor

- [`init(assetReaderTrackOutput:)`](avassetreaderoutputcaptionadaptor/init(assetreadertrackoutput_)~61814d.md) — Creates a caption adaptor that reads from a track output. *(deprecated)*

### Accessing the track output

- [`assetReaderTrackOutput`](avassetreaderoutputcaptionadaptor/assetreadertrackoutput.md) — The associated asset reader track output. *(deprecated)*

### Managing the validation delegate

- [`validationDelegate`](avassetreaderoutputcaptionadaptor/validationdelegate.md) — A delegate object that handles callbacks to the caption adaptor.
- [`AVAssetReaderCaptionValidationHandling`](avassetreadercaptionvalidationhandling.md) — A protocol that defines the methods for caption validation events.

### Reading caption groups

- [`nextCaptionGroup()`](avassetreaderoutputcaptionadaptor/nextcaptiongroup().md) — Returns the next caption group. *(deprecated)*
- [`captionsNotPresentInPreviousGroups(in:)`](avassetreaderoutputcaptionadaptor/captionsnotpresentinpreviousgroups(in_)~928b31.md) — Returns the set of captions in the caption group that weren’t vended by the adaptor. *(deprecated)*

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

- [`AVAssetWriterInputCaptionAdaptor`](avassetwriterinputcaptionadaptor.md) — An object that appends captions to an asset writer input. *(deprecated)*
