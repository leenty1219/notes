---
title: "AVAssetWriterInputPassDescription"
path: /documentation/avfoundation/avassetwriterinputpassdescription
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputpassdescription
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetWriterInputPassDescription

*Class*

An object that defines the interface to query for the requirements of the current pass.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetWriterInputPassDescription
```

## Topics

### Getting source time ranges

- [`sourceTimeRanges`](avassetwriterinputpassdescription/sourcetimeranges.md) — An array of time ranges.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing multiple-pass encoding

- [`canPerformMultiplePasses`](avassetwriterinput/canperformmultiplepasses.md) — A Boolean value that indicates whether the input may perform multiple passes over appended media data.
- [`currentPassDescription`](avassetwriterinput/currentpassdescription.md) — An object that describes the requirements for the current pass.
- [`markCurrentPassAsFinished()`](avassetwriterinput/markcurrentpassasfinished().md) — Tells the input to analyze the appended media to determine whether it can improve the results by reencoding certain segments.
- [`performsMultiPassEncodingIfSupported`](avassetwriterinput/performsmultipassencodingifsupported.md) — A Boolean value that indicates whether the input attempts to encode the source media data using multiple passes.
- [`respondToEachPassDescription(on:using:)`](avassetwriterinput/respondtoeachpassdescription(on_using_)~ab25f7.md) — Tells the input to invoke a callback whenever it begins a new pass.
- [`AVAssetWriterInput.MultiPassController`](avassetwriterinput/multipasscontroller.md) — Provides an interface to receive an async sequence of pass descriptions for the writer input receiver, if multi-pass is supported.
